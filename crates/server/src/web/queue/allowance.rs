use std::time::Duration;

use site::Step;
use tokio::time::Instant;

/// How much searches may take.
#[derive(Debug, Clone, Copy)]
pub struct Allowance {
    /// The part of one core, in percent.
    pub share: u32,
    /// How long someone waits before they are told to come again.
    pub wait: Duration,
    /// How many wait at most.
    pub room: usize,
    /// The most bytes of a site's words one of them reads.
    pub most: u64,
}

impl Allowance {
    /// How long after a search that `took` so long there is none.
    pub(super) fn rest(self, took: Duration) -> Duration {
        let share = self.share.clamp(1, 100);
        took * (100 - share) / share
    }

    /// Whether a search that began so long ago has time for a step. Looking has a fifth of the time someone waits and showing
    /// another, both with the rest that follows, so each who goes before someone takes two fifths of it at most.
    pub(super) fn more(self, step: Step, since: Instant) -> bool {
        let fifth = self.wait * self.share.min(100) / 100 / 5;
        let steps = match step {
            Step::Look => 1,
            Step::Show => 2,
        };
        since.elapsed() < fifth * steps
    }
}
