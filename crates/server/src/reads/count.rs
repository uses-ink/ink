use std::cmp::Reverse;
use std::collections::BTreeMap;

use jiff::ToSpan as _;
use jiff::civil::Date;
use model::Route;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

/// How often the pages of one site were read, and where readers came from.
#[serde_as]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Count {
    /// The first day one was.
    pub since: Option<Date>,
    /// Each page that ever was.
    #[serde_as(as = "BTreeMap<DisplayFromStr, _>")]
    pub pages: BTreeMap<Route, Tally>,
    /// The hosts whose links were followed.
    pub from: BTreeMap<String, Tally>,
}

/// How often something happened: in all, and on each of the last days.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tally {
    /// In all.
    pub all: u64,
    /// On each day that is still told apart.
    pub days: BTreeMap<Date, u64>,
}

impl Count {
    /// How many days are told apart, today among them.
    pub const DAYS: usize = 30;
    /// The most hosts that are kept: any reader can make one up. Those that led here least go first.
    pub(super) const HOSTS: usize = 500;

    /// A page was read.
    pub fn note(&mut self, today: Date, page: &Route, from: Option<String>) {
        self.since.get_or_insert(today);
        self.pages.entry(page.clone()).or_default().note(today);
        // While there is no more room, someone who makes up hosts pushes no real one out.
        if let Some(from) = from.filter(|from| self.from.len() < Self::HOSTS || self.from.contains_key(from)) {
            self.from.entry(from).or_default().note(today);
        }
    }

    /// With what another has counted, and without the days that are over by `today`.
    pub fn add(&mut self, other: &Self, today: Date) {
        self.since = [self.since, other.since].into_iter().flatten().min();
        let first = Self::first(today);
        Self::sum(&mut self.pages, &other.pages, first);
        Self::sum(&mut self.from, &other.from, first);
        if self.from.len() > Self::HOSTS {
            let mut hosts: Vec<_> = std::mem::take(&mut self.from).into_iter().collect();
            hosts.sort_by_key(|(_, tally)| Reverse(tally.all));
            hosts.truncate(Self::HOSTS);
            self.from = hosts.into_iter().collect();
        }
    }

    fn sum<K: Ord + Clone>(to: &mut BTreeMap<K, Tally>, more: &BTreeMap<K, Tally>, first: Date) {
        for (key, tally) in more {
            to.entry(key.clone()).or_default().add(tally);
        }
        for tally in to.values_mut() {
            tally.days = tally.days.split_off(&first);
        }
    }

    /// The first of the days that are told apart.
    fn first(today: Date) -> Date {
        today.saturating_sub((i64::try_from(Self::DAYS).unwrap_or(i64::MAX) - 1).days())
    }

    /// How many pages were read in all.
    pub fn all(&self) -> u64 {
        self.pages.values().map(|tally| tally.all).sum()
    }

    /// How many were read on each of the last days, the first of them first.
    pub fn days(&self, today: Date) -> Vec<u64> {
        let on = |day: Date| self.pages.values().filter_map(|tally| tally.days.get(&day)).sum();
        Self::first(today).series(1.day()).take_while(|day| *day <= today).map(on).collect()
    }

    /// Those that were counted in the last days, the most first.
    pub fn top<K: Ord>(of: &BTreeMap<K, Tally>, today: Date) -> Vec<(&K, u64)> {
        let first = Self::first(today);
        let lately = |tally: &Tally| tally.days.range(first..=today).map(|(_, count)| count).sum::<u64>();
        let mut top: Vec<_> = of.iter().map(|(key, tally)| (key, lately(tally))).filter(|(_, n)| *n > 0).collect();
        top.sort_by_key(|(_, count)| Reverse(*count));
        top
    }
}

impl Tally {
    fn note(&mut self, today: Date) {
        self.all += 1;
        *self.days.entry(today).or_default() += 1;
    }

    fn add(&mut self, other: &Self) {
        self.all += other.all;
        for (day, count) in &other.days {
            *self.days.entry(*day).or_default() += count;
        }
    }
}
