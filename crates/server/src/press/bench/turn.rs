use std::num::NonZeroUsize;
use std::sync::Arc;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// How many builds may be at work at once, and how many of those that others go before.
#[derive(Debug)]
pub struct Turns {
    all: Arc<Semaphore>,
    /// For those [behind](Rank::Behind).
    behind: Arc<Semaphore>,
    /// The same number, however many are at work.
    most: NonZeroUsize,
}

/// The right to be at work, until dropped.
#[derive(Debug)]
pub struct Turn {
    _one: OwnedSemaphorePermit,
    _behind: Option<OwnedSemaphorePermit>,
}

/// Whom a turn is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    /// Someone who waits for what they sent.
    First,
    /// Nobody who waits, or someone whose last build used up all its time: these leave one turn to the others.
    Behind,
}

impl Turns {
    pub fn new(all: NonZeroUsize) -> Self {
        let most = NonZeroUsize::new(all.get() - 1).unwrap_or(all);
        let lot = |many: NonZeroUsize| Arc::new(Semaphore::new(many.get()));
        Self { all: lot(all), behind: lot(most), most }
    }

    /// The right to be at work, once fewer are than may. It comes before memory, or some would hold that and wait.
    pub async fn turn(&self, rank: Rank) -> Option<Turn> {
        // First, or those behind would wait in the way of the others.
        let behind = match rank {
            Rank::First => None,
            Rank::Behind => Some(Arc::clone(&self.behind).acquire_owned().await.ok()?),
        };
        Some(Turn { _one: Arc::clone(&self.all).acquire_owned().await.ok()?, _behind: behind })
    }

    /// How many builds that nobody waits for may be at work at once: all but one, or the only one there is.
    pub const fn behind(&self) -> usize {
        self.most.get()
    }
}
