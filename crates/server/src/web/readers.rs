use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};

use futures_util::task::AtomicWaker;
use tokio::time::Instant;

/// Everyone connected to read, so that who stands still makes room for who comes.
#[derive(Debug)]
pub struct Readers {
    most: usize,
    start: Instant,
    here: Mutex<Here>,
}

#[derive(Debug, Default)]
struct Here {
    /// How many came so far.
    came: u64,
    open: BTreeMap<u64, Arc<Reader>>,
}

/// One connection, as whoever needs its seat sees it.
#[derive(Debug, Default)]
struct Reader {
    /// When something last went over it, in milliseconds since the start.
    moved: AtomicU64,
    /// Whether its seat is another's now.
    gone: AtomicBool,
    task: AtomicWaker,
}

/// A connection's room among those open; given back when dropped.
#[derive(Debug)]
pub struct Seat {
    readers: Arc<Readers>,
    id: u64,
    reader: Arc<Reader>,
}

impl Readers {
    /// Room for `most` at once.
    pub fn new(most: usize) -> Arc<Self> {
        Arc::new(Self { most, start: Instant::now(), here: Mutex::default() })
    }

    /// A seat for whoever just came. When all are taken it is the one of who stood still longest: a page is sent in
    /// no time, so that is hardly ever someone who reads.
    pub fn seat(self: &Arc<Self>) -> Seat {
        let reader = Arc::new(Reader { moved: self.now().into(), ..Reader::default() });
        let mut here = self.here();
        if here.open.len() >= self.most
            && let Some(quiet) = here.quietest().and_then(|id| here.open.remove(&id))
        {
            quiet.gone.store(true, Ordering::Release);
            quiet.task.wake();
        }
        here.came += 1;
        let id = here.came;
        here.open.insert(id, Arc::clone(&reader));
        Seat { readers: Arc::clone(self), id, reader }
    }

    fn now(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn here(&self) -> MutexGuard<'_, Here> {
        self.here.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Here {
    /// The connection that stood still longest.
    fn quietest(&self) -> Option<u64> {
        self.open.iter().min_by_key(|(_, reader)| reader.moved.load(Ordering::Relaxed)).map(|(id, _)| *id)
    }
}

impl Seat {
    /// Notes that something went over the connection just now.
    pub fn moved(&self) {
        self.reader.moved.store(self.readers.now(), Ordering::Relaxed);
    }

    /// Ready once the seat is another's.
    pub fn poll_gone(&self, cx: &Context<'_>) -> Poll<()> {
        self.reader.task.register(cx.waker());
        if self.reader.gone.load(Ordering::Acquire) { Poll::Ready(()) } else { Poll::Pending }
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        self.readers.here().open.remove(&self.id);
    }
}
