mod bars;

use std::cmp::Reverse;
use std::collections::BTreeMap;

use jiff::civil::DateTime;

use super::count::Count;
use super::fetcher::Fetcher;
use super::few::Few;
use super::page::Page;
use super::run::{Day, Step as _};
use super::series::Series;
use super::source::{Host, Source};
use super::span::Span;
pub use bars::{Bars, Pace};

/// What a count says of one time, up to a moment.
#[derive(Debug, Clone, Copy)]
pub struct Over<'a> {
    pub count: &'a Count,
    pub span: Span,
    pub now: DateTime,
}

/// How often something happened, and how often in as much time before if that was counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Often {
    pub now: u64,
    pub before: Option<u64>,
}

/// An address where nothing is, and where those were who went there, the most first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Astray<'a> {
    /// None for all those the site never had.
    pub page: Option<&'a Page>,
    /// A host without a name stands for all that have none.
    pub from: Vec<(Source<Option<&'a Host>>, u64)>,
}

impl Often {
    /// How often both did.
    fn and(self, other: Self) -> Self {
        let before = self.before.zip(other.before).map(|(one, other)| one + other);
        Self { now: self.now + other.now, before }
    }
}

impl<'a> Over<'a> {
    /// How often anything was read.
    pub fn all(&self) -> Often {
        Often { now: self.count.site.over(self.span, self.now), before: self.count.before(self.span, self.now) }
    }

    /// How often one thing was.
    pub fn of(&self, series: &Series) -> Often {
        let before = self.count.compared(self.span, self.now).map(|_| series.before(self.span, self.now));
        Often { now: series.over(self.span, self.now), before }
    }

    /// What was read, the most first.
    pub fn pages(&self) -> Vec<(&'a Page, Often)> {
        self.top(&self.count.pages)
    }

    /// Whose links were followed, those that are named.
    pub fn hosts(&self) -> Vec<(&'a Host, Often)> {
        let mut hosts = self.top(&self.count.from);
        hosts.retain(|(host, _)| self.named(host));
        hosts
    }

    /// Whether a host is named. It may be someone's own, so it has to come a second time.
    fn named(&self, host: &Host) -> bool {
        let lost = self
            .count
            .lost
            .iter()
            .filter(|((_, from), _)| from.as_ref() == Source::Host(host))
            .map(|(_, count)| count.all);
        self.count.from.get(host).map_or(0, |count| count.all) + lost.sum::<u64>() > 1
    }

    /// What led here that is no host with a name: another page of the site, what is not said, and hosts that are not named.
    pub fn rest(&self) -> [(Source<()>, Often); 3] {
        let once = self.count.from.iter().filter(|(host, _)| !self.named(host));
        let other = once.fold(self.of(&self.count.other), |all, (_, count)| all.and(self.of(count)));
        let Count { own, unsaid, .. } = self.count;
        [(Source::Own, self.of(own)), (Source::Unsaid, self.of(unsaid)), (Source::Host(()), other)]
    }

    /// Whose links to one page were followed, those that are named.
    pub fn links(&self, to: &Page) -> Vec<(&'a Host, u64)> {
        let all = self.top(&self.count.links).into_iter();
        let all = all.filter(|((page, host), _)| page == to && self.named(host));
        all.map(|((_, host), reads)| (host, reads.now)).collect()
    }

    /// Where nothing is, the most first, and last all that the site never had.
    pub fn lost(&self) -> Vec<Astray<'a>> {
        let mut all: BTreeMap<Option<&Page>, BTreeMap<Source<Option<&Host>>, u64>> = BTreeMap::new();
        let missed = (None, Source::Host(None), self.count.missed.over(self.span, self.now));
        let lost = self.top(&self.count.lost).into_iter().map(|((page, from), often)| {
            (page.as_ref(), from.as_ref().map(|host| Some(host).filter(|host| self.named(host))), often.now)
        });
        for (page, from, now) in lost.chain([missed].into_iter().filter(|(.., now)| *now > 0)) {
            *all.entry(page).or_default().entry(from).or_default() += now;
        }
        let each = all.into_iter().map(|(page, from)| {
            let mut from: Vec<_> = from.into_iter().collect();
            from.sort_by_key(|(_, count)| Reverse(*count));
            Astray { page, from }
        });
        let mut all: Vec<_> = each.collect();
        all.sort_by_key(|astray| (astray.page.is_none(), Reverse(Self::sum(&astray.from))));
        all
    }

    /// How often these sent someone.
    pub fn sum<S>(sources: &[(S, u64)]) -> u64 {
        sources.iter().map(|(_, count)| count).sum()
    }

    /// Who fetches the feed for how many, as they last said.
    pub fn feeds(&self) -> Vec<(&'a Fetcher, u64)> {
        let today = Day::of(self.now);
        let on = self.count.feeds.iter().filter_map(|(fetcher, follow)| Some((fetcher, follow.on(today)?)));
        let mut feeds: Vec<_> = on.collect();
        feeds.sort_by_key(|(_, many)| Reverse(*many));
        feeds
    }

    /// How many followed the feed that day.
    pub fn follow(&self, day: Day) -> u64 {
        self.count.feeds.iter().filter_map(|(_, follow)| follow.on(day)).sum()
    }

    fn top<K: Ord, const MOST: usize>(&self, of: &'a Few<K, Series, MOST>) -> Vec<(&'a K, Often)> {
        let mut top: Vec<_> = of.iter().map(|(key, count)| (key, self.of(count))).collect();
        top.retain(|(_, reads)| reads.now > 0);
        top.sort_by_key(|(_, reads)| Reverse(reads.now));
        top
    }
}
