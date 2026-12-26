use std::sync::{Mutex, MutexGuard, PoisonError};

use jiff::Timestamp;
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use model::Why;

use super::aged::{Aged, Uptime};
use super::run::{Day, Step as _};
use crate::kept::Kept;
use crate::layout::Layout;

/// What day reads are counted on, and when a day has passed.
#[derive(Debug)]
pub struct Dates {
    clock: fn() -> Timestamp,
    up: fn() -> Uptime,
    kept: Kept<Aged>,
    now: Mutex<Seen>,
}

#[derive(Debug, Default)]
struct Seen {
    last: Aged,
    /// The day of the last one since the server started: a start makes it once more, for the one before may not have ended.
    here: Option<Day>,
}

impl Dates {
    /// Where it is not written down when numbers last aged, the last day that is `known` of stands for it.
    pub fn new(
        layout: &Layout,
        clock: fn() -> Timestamp,
        up: fn() -> Uptime,
        known: impl FnOnce() -> Option<Day>,
    ) -> Self {
        let kept = Kept::<Aged>::at(layout.aged());
        let last = kept.read().unwrap_or_else(|error| {
            tracing::warn!(error = %Why::of(&error), "the day numbers last aged is lost, and the last day anything was counted stands for it");
            None
        });
        let last = last.unwrap_or_else(|| Aged { day: known(), leap: None });
        let now = Mutex::new(Seen { last, here: None });
        Self { clock, up, kept, now }
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn clocked(&self) -> DateTime {
        TimeZone::UTC.to_datetime((self.clock)())
    }

    /// The moment it is, in UTC, but never on a day before the last they aged on.
    pub fn now(&self) -> DateTime {
        self.seen().last.dates(self.clocked())
    }

    /// The moment names are weighed at when there is no room for all.
    pub fn weighs(&self) -> DateTime {
        self.seen().last.weighs(self.clocked())
    }

    /// The moment by which what is over is let go, when it is time for that; [`gone`](Self::gone) says that it was.
    pub fn over(&self) -> Option<DateTime> {
        let now = self.clocked();
        let today = Day::of(now);
        let mut seen = self.seen();
        let was = seen.last.clone();
        let passes = seen.last.passes(today, &(self.up)());
        let here = seen.here == Some(today);
        // One that is believed after a day is written down once they aged.
        let changed = (seen.last != was && (here || !passes)).then(|| seen.last.clone());
        // Whoever counts a read does not wait for the disk.
        drop(seen);
        if let Some(aged) = changed {
            if let Some(last) = was.day.filter(|_| !passes && was.leap.is_none()) {
                tracing::warn!(today = %today.0, last = %last.0, "the clock leapt: what is over stays until a day has passed");
            }
            self.keep(&aged);
        }
        (passes && !here).then_some(now)
    }

    /// What was over at that moment is let go.
    pub fn gone(&self, at: DateTime) {
        let today = Day::of(at);
        let last = Aged { day: Some(today), leap: None };
        *self.seen() = Seen { last: last.clone(), here: Some(today) };
        self.keep(&last);
    }

    fn keep(&self, aged: &Aged) {
        if let Err(error) = self.kept.replace(aged) {
            tracing::error!(error = %Why::of(&error), "that numbers aged today is not written down");
        }
    }
}
