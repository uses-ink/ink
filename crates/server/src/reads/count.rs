use std::ops::RangeInclusive;

use jiff::civil::DateTime;
use model::Route;
use serde::{Deserialize, Serialize};

use super::fetcher::{Fetcher, Follow};
use super::few::{Few, Weigh as _};
use super::page::Page;
use super::run::{Day, Hour, Month, Run, Step as _};
use super::series::Series;
use super::source::{Host, Named, Source};
use super::span::Span;

/// How often the pages of one site were read, and where readers came from.
///
/// Nothing here is about two reads together: each is added to a few sums and forgotten.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Count {
    /// The day it began anew, because what was counted before could not be read.
    pub anew: Option<Day>,
    /// All of them.
    pub site: Series,
    /// All of them by the hour. Not told apart by page or by host: that would be one reader at a time.
    pub hours: Run<Hour>,
    /// Each page or file that was read, those that are gone too.
    pub pages: Few<Page, Series, { Count::PAGES }>,
    /// The hosts whose links were followed. These and the next three are all there are.
    pub from: Few<Host, Series, { Count::HOSTS }>,
    /// Those that came from another page of the site.
    pub own: Series,
    /// Those that came from where nobody said, or from no name in the public DNS.
    pub unsaid: Series,
    /// Those that came from a host that is not told apart: there was no room for it, or nothing came from it for long.
    pub other: Series,
    /// Those that came from a host to a page.
    pub links: Few<(Page, Host), Series, { Count::LINKS }>,
    /// Where nothing is, and where those were who went there. Only an address the site once had is written down, for its
    /// writer gave it out: any other may be meant for one person, or made up, and counts without it.
    pub lost: Few<(Option<Page>, Source), Series, { Count::LOST }>,
    /// Those that came to where nothing is and are not among these, for want of room.
    pub missed: Series,
    /// Who fetches the feed for many.
    pub feeds: Few<Fetcher, Follow, { Count::FEEDS }>,
}

/// Something a request tells that is counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hit<'r> {
    /// Someone opened a page, or a file that is read by itself.
    Read(Route, Source<Named<'r>>),
    /// Someone opened an address where nothing is.
    Lost(Route, Source<Named<'r>>),
    /// A program asked for the feed, for so many.
    Feed(Fetcher, u32),
}

impl Count {
    /// The most pages. Only a writer can make one, but they can go on renaming it.
    pub(super) const PAGES: usize = 5000;
    /// The most hosts: any reader can make one up, and so with all below.
    pub(super) const HOSTS: usize = 500;
    pub(super) const LINKS: usize = 2000;
    pub(super) const LOST: usize = 200;
    pub(super) const FEEDS: usize = 50;

    pub fn note(&mut self, now: DateTime, hit: Hit<'_>) {
        match hit {
            Hit::Read(route, source) => {
                self.site.note(now);
                self.hours.add(Hour::of(now), 1);
                let page = Page::read(route);
                if let Some(count) = page.clone().and_then(|page| self.pages.at(page)) {
                    count.note(now);
                }
                match source {
                    Source::Own => self.own.note(now),
                    Source::Unsaid => self.unsaid.note(now),
                    Source::Host(named) => {
                        let host = self.host(&named);
                        self.from.at(host.clone()).unwrap_or(&mut self.other).note(now);
                        if let Some(count) = page.and_then(|page| self.links.at((page, host))) {
                            count.note(now);
                        }
                    }
                }
            }
            Hit::Lost(route, source) => {
                let source = source.map(|named| self.host(&named));
                self.lost.at((Page::read(route), source)).unwrap_or(&mut self.missed).note(now);
            }
            Hit::Feed(fetcher, many) => {
                if let Some(follow) = self.feeds.at(fetcher) {
                    follow.note(now, many);
                }
            }
        }
    }

    fn host(&self, named: &Named<'_>) -> Host {
        self.from.held(named.as_str()).cloned().unwrap_or_else(|| named.into())
    }

    /// The same, with what was counted since and is not written down yet. Here an address nobody read at goes for good.
    pub fn take(&mut self, mut new: Self, now: DateTime) {
        let had = |page: &Page| self.pages.get(page).is_some() || new.pages.get(page).is_some();
        new.lost = std::mem::take(&mut new.lost).by(|(page, source)| (page.filter(had), source));
        self.add(&new, now);
    }

    /// With what another counted later.
    pub fn add(&mut self, later: &Self, now: DateTime) {
        self.hours.merge(&later.hours);
        self.pages.add(&later.pages, now);
        self.links.add(&later.links, now);
        self.feeds.add(&later.feeds, now);
        // What has no name any more still counts.
        self.other.merge(&self.from.add(&later.from, now));
        self.missed.merge(&self.lost.add(&later.lost, now));
        self.site.merge(&later.site);
        self.own.merge(&later.own);
        self.unsaid.merge(&later.unsaid);
        self.other.merge(&later.other);
        self.missed.merge(&later.missed);
    }

    /// Lets go of what is over by now.
    pub fn age(&mut self, now: DateTime) {
        self.hours.trim(Hour::of(now));
        self.pages.trim(now);
        self.links.age(now);
        self.feeds.age(now);
        self.other.merge(&self.from.age(now));
        self.missed.merge(&self.lost.age(now));
        for all in [&mut self.site, &mut self.own, &mut self.unsaid, &mut self.other, &mut self.missed] {
            all.trim(now);
        }
    }

    /// Forgets the addresses that lead somewhere again.
    pub fn found(&mut self, has: impl Fn(&Route) -> bool) {
        self.lost.keep(|(page, _)| page.as_ref().is_none_or(|page| !has(&page.0)));
    }

    /// How often anything was read in as much time before; `None` when not all of that was counted, or there is no before.
    pub fn before(&self, span: Span, now: DateTime) -> Option<u64> {
        let past = self.compared(span, now)?;
        // Today is not over, so neither is the day it is compared with, as long as hours tell where to cut that.
        let rest = Hour::of(past).on(1)..=Hour(past.date().at(23, 0, 0, 0));
        let cut = if matches!(span, Span::Days(_)) { self.hours.sum(rest) } else { 0 };
        Some(self.site.before(span, now).saturating_sub(cut))
    }

    /// The same moment one such time ago, when all of the time before that was counted too.
    pub fn compared(&self, span: Span, now: DateTime) -> Option<DateTime> {
        let past = span.past(now)?;
        let first = match span {
            Span::Days(_) => {
                let days: RangeInclusive<Day> = span.steps(past);
                *days.start()
            }
            Span::Months(_) => {
                let months: RangeInclusive<Month> = span.steps(past);
                Day(months.start().0)
            }
            Span::All => return None,
        };
        let kept = matches!(span, Span::Months(_)) || first >= Self::first(now);
        (kept && self.site.since.is_some_and(|since| since <= first)).then_some(past)
    }

    /// The first of the days that are told apart by now.
    pub fn first(now: DateTime) -> Day {
        let kept = Day::KEPT.and_then(|kept| i64::try_from(kept).ok()).unwrap_or(i64::MAX);
        Day::of(now).on(1 - kept)
    }
}
