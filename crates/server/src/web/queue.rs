use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use model::Handle;
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout};

use crate::crowd::Place;

/// Where those who search wait. One search runs at a time on the whole server, and after it none for so long that they
/// take no more than their share of a core. The next is one of the site that had the least of it since nobody waited, so
/// that a site which is flooded holds up its own readers.
#[derive(Debug)]
pub struct Queue {
    pub allowance: Allowance,
    state: Mutex<State>,
}

/// How much searches may take.
#[derive(Debug, Clone, Copy)]
pub struct Allowance {
    /// The part of one core, in percent.
    pub share: u32,
    /// How long someone waits before they are told to come again.
    pub wait: Duration,
    /// The most bytes of a site's words one of them reads.
    pub most: u64,
}

#[derive(Debug, Default)]
struct State {
    /// Whether a search runs, or rests.
    busy: bool,
    /// Those who wait, in the order they came.
    waiting: BTreeMap<u64, Waiting>,
    /// How many came.
    came: u64,
    /// What each site had since nobody waited.
    had: BTreeMap<Handle, Duration>,
}

#[derive(Debug)]
struct Waiting {
    site: Handle,
    reader: Option<Place>,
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

impl Allowance {
    /// How long after a search that `took` so long there is none.
    fn rest(self, took: Duration) -> Duration {
        let share = self.share.clamp(1, 100);
        took * (100 - share) / share
    }
}

impl Queue {
    pub fn new(allowance: Allowance) -> Arc<Self> {
        Arc::new(Self { allowance, state: Mutex::default() })
    }

    /// Waits to search a site; `None` when it takes too long, or when the same reader asked for something else meanwhile:
    /// each has one place on the whole server. Who is not known has one for every search.
    pub async fn enter(self: &Arc<Self>, site: &Handle, reader: Option<Place>) -> Option<Go> {
        let (_held, told) = self.join(site, reader);
        self.next();
        timeout(self.allowance.wait, told).await.ok()?.ok()
    }

    /// Takes a place, from the same reader if they have one: who waited in it hears that nobody will tell them.
    fn join(&self, site: &Handle, reader: Option<Place>) -> (Held<'_>, oneshot::Receiver<Go>) {
        let (tell, told) = oneshot::channel();
        let mut state = self.state();
        state.came += 1;
        let number = state.came;
        state.waiting.retain(|_, other| reader.is_none() || other.reader != reader);
        state.waiting.insert(number, Waiting { site: site.clone(), reader, tell });
        (Held(self, number), told)
    }

    /// Lets the next one search, when none does.
    fn next(self: &Arc<Self>) {
        let mut state = self.state();
        if state.busy {
            return;
        }
        let had = |waiting: &Waiting| state.had.get(&waiting.site).copied().unwrap_or_default();
        let next = state.waiting.iter().min_by_key(|(number, waiting)| (had(waiting), **number));
        let Some(number) = next.map(|(number, _)| *number) else { return state.had.clear() };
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

impl Drop for Go {
    fn drop(&mut self) {
        let took = self.since.elapsed();
        *self.queue.state().had.entry(self.site.clone()).or_default() += took;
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
mod tests {
    use std::net::IpAddr;
    use std::sync::Mutex;
    use std::time::Duration;

    use tokio::time::{Instant, sleep};

    use super::{Allowance, Queue};

    const SECOND: Duration = Duration::from_secs(1);
    const PACE: Allowance = Allowance { most: 0, share: 20, wait: Duration::from_secs(60) };

    fn reader(n: u8) -> super::Place {
        IpAddr::from([198, 51, 100, n]).into()
    }

    /// Who got to search, and when, of those who all come at once and take a second each.
    async fn order(pace: Allowance, asked: &[(&'static str, Option<super::Place>)]) -> Vec<(usize, u64)> {
        let (queue, start, done) = (Queue::new(pace), Instant::now(), Mutex::new(Vec::new()));
        let one = |(n, (site, reader)): (usize, &(&'static str, Option<super::Place>))| {
            let (queue, done, site, reader) = (&queue, &done, site.parse().unwrap(), *reader);
            async move {
                let Some(go) = queue.enter(&site, reader).await else { return };
                done.lock().unwrap().push((n, start.elapsed().as_secs()));
                sleep(SECOND).await;
                drop(go);
            }
        };
        futures_util::future::join_all(asked.iter().enumerate().map(one)).await;
        assert!((queue.waiting() == 0), "nobody keeps a place");
        done.into_inner().unwrap()
    }

    #[tokio::test(start_paused = true)]
    async fn one_searches_at_a_time_and_then_there_is_a_rest() {
        assert_eq!(order(PACE, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0), (1, 5)]);
        let all = Allowance { share: 100, ..PACE };
        assert_eq!(order(all, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0), (1, 1)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_site_that_had_less_goes_before_one_that_is_flooded() {
        let flood = (1..=9).map(|n| ("wren", Some(reader(n))));
        let asked: Vec<_> = flood.chain([("ada", Some(reader(10))), ("ada", Some(reader(11)))]).collect();
        let order: Vec<usize> = order(PACE, &asked).await.into_iter().map(|(n, _)| n).collect();
        assert_eq!(order[..4], [0, 9, 1, 10], "they take turns, each in the order they came");
    }

    #[tokio::test(start_paused = true)]
    async fn a_reader_has_one_place_and_the_last_they_took_counts() {
        let twice = [
            ("wren", Some(reader(1))),
            ("wren", Some(reader(2))),
            ("ada", Some(reader(2))),
            ("wren", None),
            ("wren", None),
        ];
        let went: Vec<usize> = order(PACE, &twice).await.into_iter().map(|(n, _)| n).collect();
        assert_eq!(went, [0, 2, 3, 4], "and who is not known is not one with another");
    }

    #[tokio::test(start_paused = true)]
    async fn who_waits_too_long_or_goes_away_gives_the_place_back() {
        let short = Allowance { wait: 3 * SECOND, ..PACE };
        assert_eq!(order(short, &[("wren", Some(reader(1))), ("wren", Some(reader(2)))]).await, [(0, 0)]);
        let queue = Queue::new(PACE);
        let site = "wren".parse().unwrap();
        let first = queue.enter(&site, Some(reader(1))).await.unwrap();
        let gone = tokio::time::timeout(SECOND, queue.enter(&site, Some(reader(2)))).await;
        assert!(gone.is_err() && (queue.waiting() == 0));
        drop(first);
        assert!(queue.enter(&site, Some(reader(3))).await.is_some());
    }
}
