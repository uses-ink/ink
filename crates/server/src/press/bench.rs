use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use disk::Room;
use model::Handle;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;

use super::Desk;
use super::hand::Hand;
use super::ledger::{Lease, Ledger};

/// Who reads what writers send, and the memory there is for it. A hand that is done stays ready for the next build of the same
/// writer, with no more memory than it holds, until another needs that or it was of no use for a while.
#[derive(Debug)]
pub struct Bench {
    ledger: Ledger,
    /// How many may be at work at once.
    turns: Arc<Semaphore>,
    seats: Mutex<Seats>,
    /// How long one is kept ready.
    ready: Duration,
}

#[derive(Debug, Default)]
struct Seats {
    /// Who is ready, whoever has been for longest first.
    ready: VecDeque<Seat>,
    /// How many wait for memory.
    wanted: usize,
}

/// A hand with its memory, at work for one desk.
#[derive(Debug)]
pub struct Seat {
    pub hand: Hand,
    desk: Arc<Desk>,
    pub given: Given,
    since: Instant,
    /// Given back last, when all the hand took is.
    lease: Lease,
}

/// What a hand is told when it starts and keeps to: asked before it starts, so that no change is missed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Given {
    /// The folder, which is all it may read.
    pub folder: Option<(u64, u64)>,
    /// The room it builds within.
    room: Room,
}

impl Given {
    pub fn of(desk: &Desk) -> Self {
        Self { folder: tokio::task::block_in_place(|| desk.inbox.id()), room: desk.inbox.room() }
    }
}

/// The right to be at work.
pub type Turn = OwnedSemaphorePermit;

/// One who waits for memory, until dropped.
struct Want<'a>(&'a Bench);

impl Drop for Want<'_> {
    fn drop(&mut self) {
        self.0.seats().wanted -= 1;
    }
}

impl Seat {
    pub fn new(hand: Hand, desk: &Arc<Desk>, given: Given, lease: Lease) -> Self {
        Self { hand, desk: Arc::clone(desk), given, since: Instant::now(), lease }
    }

    /// How much memory it has.
    pub fn bytes(&self) -> u64 {
        self.lease.bytes()
    }

    /// Ends the hand, and then gives back its memory.
    pub async fn clear(self) {
        self.hand.end().await;
        drop(self.lease);
    }
}

impl Bench {
    /// What one that is ready may take beside what it holds, to hear that it is wanted.
    const SLACK: u64 = 4 << 20;

    /// One with so much memory for so many at once, that keeps whoever is done ready for so long.
    pub fn new(memory: u64, turns: NonZeroUsize, ready: Duration) -> Self {
        Self {
            ledger: Ledger::new(memory),
            turns: Arc::new(Semaphore::new(turns.get())),
            seats: Mutex::default(),
            ready,
        }
    }

    fn seats(&self) -> MutexGuard<'_, Seats> {
        self.seats.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether anyone is kept ready at all.
    pub fn lasts(&self) -> bool {
        !self.ready.is_zero()
    }

    /// The right to be at work, once fewer are than may. It comes before memory, or some would hold that and wait.
    pub async fn turn(&self) -> Option<Turn> {
        Arc::clone(&self.turns).acquire_owned().await.ok()
    }

    /// Who is ready for this desk, with at least so much memory. One that is for another of the same writer, for a folder
    /// an undo has since replaced, or for another room, would not do for this build, and one that there is no more memory
    /// for is of no use.
    pub async fn take(&self, desk: &Arc<Desk>, bytes: u64) -> Option<Seat> {
        let mut seat = self.remove(&desk.handle)?;
        if seat.desk.same(desk) && seat.given == Given::of(desk) {
            loop {
                if seat.lease.bytes() >= bytes || self.ledger.resize(&mut seat.lease, bytes) {
                    if seat.hand.limit(seat.lease.bytes()) {
                        return Some(seat);
                    }
                    break;
                }
                let Some(oldest) = self.oldest() else { break };
                oldest.clear().await;
            }
        }
        seat.clear().await;
        None
    }

    /// Ends who is ready for a writer, if anyone is.
    pub async fn dismiss(&self, handle: &Handle) {
        if let Some(seat) = self.remove(handle) {
            seat.clear().await;
        }
    }

    fn remove(&self, handle: &Handle) -> Option<Seat> {
        let mut seats = self.seats();
        let at = seats.ready.iter().position(|seat| seat.desk.handle == *handle)?;
        seats.ready.remove(at)
    }

    fn oldest(&self) -> Option<Seat> {
        self.seats().ready.pop_front()
    }

    /// So much memory, once there is. Those who have been ready for longest end when it is not there.
    pub async fn lend(&self, bytes: u64) -> Option<Lease> {
        self.seats().wanted += 1;
        // Counted before it looks: whoever is done from now on is not kept.
        let _want = Want(self);
        loop {
            if let Some(lease) = self.ledger.try_lend(bytes) {
                return Some(lease);
            }
            match self.oldest() {
                Some(oldest) => oldest.clear().await,
                None => return self.ledger.lend(bytes).await,
            }
        }
    }

    /// Keeps who is done ready for the next build of the same writer, unless someone waits for memory.
    pub async fn keep(self: &Arc<Self>, mut seat: Seat) {
        if let Some(usage) = seat.hand.usage() {
            let bytes = usage.now.saturating_add(Self::SLACK);
            if bytes < seat.lease.bytes() && seat.hand.limit(bytes) {
                self.ledger.resize(&mut seat.lease, bytes);
            }
        }
        let over = seat.hand.over.clone();
        let refused = {
            let mut seats = self.seats();
            if seats.wanted > 0 || !self.lasts() {
                Some(seat)
            } else {
                seats.ready.push_back(Seat { since: Instant::now(), ..seat });
                None
            }
        };
        if let Some(seat) = refused {
            seat.clear().await;
            return;
        }
        let bench = Arc::clone(self);
        tokio::spawn(async move {
            tokio::select! { () = tokio::time::sleep(bench.ready) => {} () = over.cancelled() => {} }
            while let Some(seat) = bench.stale() {
                if seat.hand.over.is_cancelled() {
                    tracing::warn!(handle = %seat.desk.handle, "a build that was ready ended by itself");
                }
                seat.clear().await;
            }
        });
    }

    /// One that was ready for as long as it may, or that ended.
    fn stale(&self) -> Option<Seat> {
        let mut seats = self.seats();
        let stale = |seat: &Seat| seat.since.elapsed() >= self.ready || seat.hand.over.is_cancelled();
        let at = seats.ready.iter().position(stale)?;
        seats.ready.remove(at)
    }
}
