mod allowance;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use model::Handle;
use site::Step;
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout};

use crate::crowd::Place;
pub use allowance::Allowance;

/// Where those who search wait. One search runs at a time on the whole server, and after it none for so long that they
/// take no more than their share of a core. The next is one of the site that had the least of it since nobody waited, so
/// that a site which is flooded holds up its own readers.
#[derive(Debug)]
pub struct Queue {
    pub allowance: Allowance,
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// Whether a search runs, or rests.
    busy: bool,
    /// Those who wait, in the order they came.
    waiting: BTreeMap<u64, Waiting>,
    /// How many came.
    came: u64,
    /// What each site had since nobody waited, counted from where it [started](Self::start).
    had: BTreeMap<Handle, Duration>,
    /// What the last site to search had by the end of it.
    reached: Duration,
}

impl State {
    /// Has a site that comes to wait start where the others are: at the least that any who wait had, and not before the last
    /// that searched. From nothing, whoever goes from one new site to the next would stay ahead of all, and so would two
    /// who do that in turns if only those who wait counted.
    fn start(&mut self, site: &Handle) {
        let waiting = self.waiting.values().filter_map(|waiting| self.had.get(&waiting.site));
        let least = waiting.min().copied().unwrap_or_default().max(self.reached);
        let had = self.had.entry(site.clone()).or_default();
        *had = least.max(*had);
    }

    /// Adds what a search of a site took.
    fn took(&mut self, site: &Handle, took: Duration) {
        let had = self.had.entry(site.clone()).or_default();
        *had += took;
        self.reached = *had;
    }

    /// Forgets what each had, for nobody waits.
    fn clear(&mut self) {
        self.had.clear();
        self.reached = Duration::ZERO;
    }
}

/// Who has one place among those who wait, wherever they ask from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seeker {
    /// Someone who reads, by where they come from.
    Reader(Place),
    /// Someone who writes, and looks through their folder.
    Writer(Handle),
}

#[derive(Debug)]
struct Waiting {
    site: Handle,
    seeker: Option<Seeker>,
    tell: oneshot::Sender<Go>,
}

/// The right to search now, until dropped.
#[derive(Debug)]
pub struct Go {
    queue: Arc<Queue>,
    site: Handle,
    since: Instant,
}

/// Someone's place among those who wait, given back when dropped.
struct Held<'a>(&'a Queue, u64);

impl Drop for Held<'_> {
    fn drop(&mut self) {
        self.0.state().waiting.remove(&self.1);
    }
}

impl Queue {
    pub fn new(allowance: Allowance) -> Arc<Self> {
        Arc::new(Self { allowance, state: Mutex::default() })
    }

    /// Waits to search a site; `None` when it takes too long, or when the same reader asked for something else meanwhile:
    /// each has one place on the whole server. Who is not known has one for every search.
    pub async fn enter(self: &Arc<Self>, site: &Handle, seeker: Option<Seeker>) -> Option<Go> {
        let (_held, told) = self.join(site, seeker);
        self.next();
        self.shed();
        timeout(self.allowance.wait, told).await.ok()?.ok()
    }

    /// Takes a place, from the same one if they have one: who waited in it hears that nobody will tell them.
    fn join(&self, site: &Handle, seeker: Option<Seeker>) -> (Held<'_>, oneshot::Receiver<Go>) {
        let (tell, told) = oneshot::channel();
        let mut state = self.state();
        state.came += 1;
        let number = state.came;
        state.waiting.retain(|_, other| seeker.is_none() || other.seeker != seeker);
        state.start(site);
        state.waiting.insert(number, Waiting { site: site.clone(), seeker, tell });
        (Held(self, number), told)
    }

    /// Sends away the last who came to the site most wait for, while more wait than there is room for: they hold a
    /// connection each, which others need to read.
    fn shed(&self) {
        let mut state = self.state();
        while state.waiting.len() > self.allowance.room {
            let mut sites: BTreeMap<&Handle, (usize, u64)> = BTreeMap::new();
            for (number, waiting) in &state.waiting {
                let (count, last) = sites.entry(&waiting.site).or_default();
                (*count, *last) = (*count + 1, *number);
            }
            let Some((_, last)) = sites.into_values().max() else { return };
            state.waiting.remove(&last);
        }
    }

    /// Lets the next one search, when none does.
    fn next(self: &Arc<Self>) {
        let mut state = self.state();
        if state.busy {
            return;
        }
        let had = |waiting: &Waiting| state.had.get(&waiting.site).copied().unwrap_or_default();
        let next = state.waiting.iter().min_by_key(|(number, waiting)| (had(waiting), **number));
        let Some(number) = next.map(|(number, _)| *number) else { return state.clear() };
        let Some(Waiting { site, tell, .. }) = state.waiting.remove(&number) else { return };
        state.busy = true;
        drop(state);
        // Who went away meanwhile gives it back at once.
        let _ = tell.send(Go { queue: Arc::clone(self), site, since: Instant::now() });
    }

    /// How many wait.
    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.state().waiting.len()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Go {
    /// Whether there is time for a step of the search.
    pub fn more(&self, step: Step) -> bool {
        self.queue.allowance.more(step, self.since)
    }
}

impl Drop for Go {
    fn drop(&mut self) {
        let took = self.since.elapsed();
        self.queue.state().took(&self.site, took);
        let (queue, rest) = (Arc::clone(&self.queue), self.queue.allowance.rest(took));
        let go = async move {
            tokio::time::sleep(rest).await;
            queue.state().busy = false;
            queue.next();
        };
        // Without a runtime the server has stopped, and nobody waits.
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(go);
        }
    }
}

#[cfg(test)]
mod tests;
