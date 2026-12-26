mod seat;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_util::task::AtomicWaker;
use jiff::Timestamp;
use tokio::time::Instant;

use crate::crowd::{Place, Seldom};
use crate::layout;
pub use seat::{Answer, Seat};

/// How many were answered when there was no room for one more, and how many of them from the address that had most.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Full {
    all: usize,
    one: usize,
}

impl Full {
    /// As the host is told it.
    pub const fn at(self, at: Timestamp) -> layout::Full {
        layout::Full { at, all: self.all, one: self.one }
    }
}

/// Everyone connected to read, counted by where they come from: when there is no room for one more, whoever has most of
/// it makes some.
#[derive(Debug)]
pub struct Readers {
    /// The most who are answered at once, and the most connections beside those.
    most: usize,
    start: Instant,
    here: Mutex<Here>,
}

#[derive(Debug, Default)]
struct Here {
    /// How many came so far.
    came: u64,
    /// The connections nobody is answered on.
    idle: BTreeMap<u64, Arc<Reader>>,
    /// Those with an answer under way, and whose it is.
    answered: BTreeMap<u64, (Place, Arc<Reader>)>,
    /// How many of those each has.
    each: BTreeMap<Place, usize>,
    /// The last time there was no room for one more, until somebody asked.
    full: Option<Full>,
    said: Seldom,
}

/// One connection, as whoever needs its seat sees it.
#[derive(Debug, Default)]
struct Reader {
    /// When something last went over it, in milliseconds since the start.
    moved: AtomicU64,
    /// Whether all of the answer was handed over to be sent.
    said: AtomicBool,
    /// Whether its seat is another's now.
    gone: AtomicBool,
    task: AtomicWaker,
    /// Whether some of the answer is here still that is to be sent.
    held: AtomicBool,
    /// Who has the next of it.
    next: AtomicWaker,
}

impl Readers {
    /// How long one who finds no room had better wait. Whoever took nothing for as long as that goes instead.
    pub const AGAIN: Duration = Duration::from_secs(10);

    /// Room to answer `most` at once.
    pub fn new(most: usize) -> Arc<Self> {
        Arc::new(Self { most, start: Instant::now(), here: Mutex::default() })
    }

    /// A seat for a connection that just came, on which nobody asked for anything yet. One that nobody is answered on is
    /// closed for it when there are too many: whoever used it opens another.
    pub fn seat(self: &Arc<Self>) -> Seat {
        let reader = Arc::new(Reader { moved: self.now().into(), ..Reader::default() });
        let mut here = self.here();
        if here.idle.len() >= self.most
            && let Some((id, _)) = Here::quietest(here.idle.iter())
            && let Some(quiet) = here.idle.remove(&id)
        {
            quiet.end();
        }
        here.came += 1;
        let id = here.came;
        here.idle.insert(id, Arc::clone(&reader));
        Seat { readers: Arc::clone(self), id, reader }
    }

    /// Whether there was no room for one more since this was last asked, and who had it.
    pub fn full(&self) -> Option<Full> {
        self.here().full.take()
    }

    fn now(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn here(&self) -> MutexGuard<'_, Here> {
        self.here.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes room for one more from there, if there is a fair way: one [where it is most crowded](Place::yields) goes, and when that is
    /// where they come from, one of their own who took nothing for as long as they would wait. Of several it is the one who
    /// took nothing for longest.
    fn room(&self, here: &mut Here, from: Place) -> bool {
        if here.answered.len() < self.most {
            return true;
        }
        let one = here.each.values().copied().max().unwrap_or(0);
        here.full = Some(Full { all: here.answered.len(), one });
        if here.said.due() {
            tracing::warn!(
                all = here.answered.len(),
                one,
                "as many readers are answered as there may be; one address has so many of them"
            );
        }
        let away = from.yields(&here.each);
        let theirs = here.answered.iter().filter(|(_, (place, _))| *place == away.unwrap_or(from));
        let Some((id, moved)) = Here::quietest(theirs.map(|(id, (_, reader))| (id, reader))) else { return false };
        if away.is_none() && Duration::from_millis(self.now().saturating_sub(moved)) < Self::AGAIN {
            return false;
        }
        if let Some(reader) = here.over(id) {
            reader.end();
        }
        true
    }
}

impl Here {
    /// Of these, the connection over which nothing went for longest, and when something last did.
    fn quietest<'a>(of: impl Iterator<Item = (&'a u64, &'a Arc<Reader>)>) -> Option<(u64, u64)> {
        of.map(|(id, reader)| (*id, reader.moved.load(Ordering::Relaxed))).min_by_key(|(_, moved)| *moved)
    }

    /// Takes one from those who are answered.
    fn over(&mut self, id: u64) -> Option<Arc<Reader>> {
        let (place, reader) = self.answered.remove(&id)?;
        match self.each.get_mut(&place) {
            Some(theirs) if *theirs > 1 => *theirs -= 1,
            _ => drop(self.each.remove(&place)),
        }
        Some(reader)
    }
}

impl Reader {
    fn end(&self) {
        self.gone.store(true, Ordering::Release);
        self.task.wake();
    }
}
