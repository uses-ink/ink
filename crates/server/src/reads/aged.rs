use std::time::Duration;

use disk::Boot;
use jiff::civil::DateTime;
use rustix::time::{ClockId, clock_gettime};
use serde::{Deserialize, Serialize};

use super::run::{Day, Step as _};

/// The last day everyone's numbers were gone through and what is over was let go. A clock may be years off, and what is let
/// go does not come back, so a day passes only when it follows one that was seen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aged {
    pub day: Option<Day>,
    /// Another day the clock went to, while nobody knows yet whether that is right.
    pub leap: Option<Leap>,
}

/// The clock after it went to a day that does not follow the one before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leap {
    /// The day it is at by now.
    pub day: Day,
    /// For how many seconds it was seen to go on from there. A machine that is off at night adds them up.
    pub ran: u64,
    /// When it was last seen.
    pub at: Uptime,
}

/// How long this system has been on, by a clock that only runs and that nobody sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Uptime {
    pub boot: Option<Boot>,
    pub seconds: i64,
}

impl Uptime {
    const DAY: Duration = Duration::from_hours(24);

    pub fn now() -> Self {
        Self { boot: Boot::now(), seconds: clock_gettime(ClockId::Boottime).tv_sec }
    }

    /// How long it is since then; `None` when the system was started anew in between.
    fn since(&self, then: &Self) -> Option<Duration> {
        let seconds = u64::try_from(self.seconds.checked_sub(then.seconds)?).ok()?;
        (self.boot == then.boot).then(|| Duration::from_secs(seconds))
    }
}

impl Aged {
    /// Whether what is over by today may go: today is the day of the last time or the next, or the clock leapt and then only went
    /// on, for as long as a day while the system was on.
    pub fn passes(&mut self, today: Day, up: &Uptime) -> bool {
        if self.day.is_some_and(|day| today == day || today == day.on(1)) {
            self.leap = None;
            return true;
        }
        let ran = match &self.leap {
            Some(leap) if leap.day <= today => leap.ran + up.since(&leap.at).unwrap_or_default().as_secs(),
            _ => 0,
        };
        self.leap = Some(Leap { day: today, ran, at: up.clone() });
        ran >= Uptime::DAY.as_secs()
    }

    /// When something that happens now is counted: no day before the last they aged on comes again.
    pub fn dates(&self, now: DateTime) -> DateTime {
        self.day.map_or(now, |day| now.max(day.0.at(0, 0, 0, 0)))
    }

    /// The moment names are weighed at when there is no room for all: while the clock is not believed, that of before.
    pub fn weighs(&self, now: DateTime) -> DateTime {
        self.day.filter(|_| self.leap.is_some()).map_or_else(|| self.dates(now), |day| day.0.at(23, 0, 0, 0))
    }
}
