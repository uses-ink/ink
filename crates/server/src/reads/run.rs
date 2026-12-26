use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use jiff::civil::{Date, DateTime};
use jiff::{ToSpan as _, Unit};
use serde::{Deserialize, Serialize};

/// A stretch of time that is told apart from the next: an hour, a day or a month, in UTC.
pub trait Step: Copy + Ord {
    /// How many of them are kept, the one that runs now among them; `None` for all there ever were.
    const KEPT: Option<usize>;

    /// The one a moment is in.
    fn of(now: DateTime) -> Self;

    /// The one so many later, or earlier when that is less than nothing.
    #[must_use]
    fn on(self, by: i64) -> Self;

    /// How many later than `first` it is.
    fn after(self, first: Self) -> i64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Hour(pub DateTime);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Day(pub Date);

/// By its first day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Month(pub Date);

impl Hour {
    /// For how many days they are kept: a week, and the day before it to compare the first with.
    pub const DAYS: u8 = 8;
}

impl Step for Hour {
    const KEPT: Option<usize> = Some(Self::DAYS as usize * 24);

    fn of(now: DateTime) -> Self {
        Self(now.date().at(now.hour(), 0, 0, 0))
    }

    fn on(self, by: i64) -> Self {
        Self(self.0.saturating_add(by.hours()))
    }

    fn after(self, first: Self) -> i64 {
        self.0.since((Unit::Hour, first.0)).map_or(0, |span| span.get_hours().into())
    }
}

impl Step for Day {
    /// Half a year: 90 days, and the 90 before to compare them with.
    const KEPT: Option<usize> = Some(180);

    fn of(now: DateTime) -> Self {
        Self(now.date())
    }

    fn on(self, by: i64) -> Self {
        Self(self.0.saturating_add(by.days()))
    }

    fn after(self, first: Self) -> i64 {
        self.0.since((Unit::Day, first.0)).map_or(0, |span| span.get_days().into())
    }
}

impl Step for Month {
    const KEPT: Option<usize> = None;

    fn of(now: DateTime) -> Self {
        Self(now.date().first_of_month())
    }

    fn on(self, by: i64) -> Self {
        Self(self.0.saturating_add(by.months()))
    }

    fn after(self, first: Self) -> i64 {
        self.0.since((Unit::Month, first.0)).map_or(0, |span| span.get_months().into())
    }
}

/// How often something happened in each hour, day or month, as long as those are told apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Dense<S>>", into = "Vec<Dense<S>>")]
#[serde(bound(serialize = "S: Step + Serialize", deserialize = "S: Step + Deserialize<'de>"))]
pub struct Run<S: Step>(BTreeMap<S, u64>);

/// The same on the disk: the first of some that are close, and the count of each from there on.
#[derive(Serialize, Deserialize)]
struct Dense<S>(S, Vec<u64>);

/// How far apart two may be that are written together: more zeros would take more room than the `]],["2026-12-26",[` of others.
const APART: i64 = 9;

impl<S: Step> Default for Run<S> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}

impl<S: Step> From<Run<S>> for Vec<Dense<S>> {
    fn from(run: Run<S>) -> Self {
        let mut all: Self = Vec::new();
        let mut last = None;
        for (at, count) in run.0 {
            let after = last.replace(at).map(|last: S| at.after(last));
            match (all.last_mut(), after) {
                (Some(Dense(_, each)), Some(after)) if after <= APART => {
                    each.extend((1..after).map(|_| 0).chain([count]));
                }
                _ => all.push(Dense(at, vec![count])),
            }
        }
        all
    }
}

impl<S: Step> From<Vec<Dense<S>>> for Run<S> {
    fn from(all: Vec<Dense<S>>) -> Self {
        let each = all.into_iter().flat_map(|Dense(first, each)| {
            (0..).zip(each).filter(|(_, count)| *count > 0).map(move |(nth, count)| (first.on(nth), count))
        });
        Self(each.collect())
    }
}

impl<S: Step> Run<S> {
    /// Adds so many to this one.
    pub fn add(&mut self, at: S, count: u64) {
        let here = self.0.entry(at).or_default();
        *here = here.saturating_add(count);
    }

    /// Puts so many there, whatever was there.
    pub fn put(&mut self, at: S, count: u64) {
        self.0.insert(at, count);
    }

    /// Adds what another counted.
    pub fn merge(&mut self, other: &Self) {
        other.iter().for_each(|(at, count)| self.add(at, count));
    }

    /// Lets go of those that are over for too long to be told apart. Those that have not begun stay: it may be the clock that is
    /// behind.
    pub fn trim(&mut self, now: S) {
        if let Some(kept) = S::KEPT {
            self.0 = self.0.split_off(&now.on(1 - i64::try_from(kept).unwrap_or(i64::MAX)));
        }
    }

    /// All of them that something happened in, the first first.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (S, u64)> {
        self.0.iter().map(|(at, count)| (*at, *count))
    }

    /// How often in all of these.
    pub fn sum(&self, over: RangeInclusive<S>) -> u64 {
        if over.start() > over.end() { 0 } else { self.0.range(over).map(|(_, count)| count).sum() }
    }

    /// How often in each of these, those with nothing too.
    pub fn each(&self, over: RangeInclusive<S>) -> Vec<u64> {
        let (first, last) = over.into_inner();
        let steps = (0..=last.after(first)).map(|nth| first.on(nth));
        steps.map(|at| self.0.get(&at).copied().unwrap_or(0)).collect()
    }
}
