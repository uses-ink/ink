use jiff::civil::DateTime;

use super::Over;
use crate::reads::count::Count;
use crate::reads::fetcher::Follow;
use crate::reads::run::{Day, Hour, Month, Run, Step};
use crate::reads::series::Series;
use crate::reads::span::Span;

/// How long each of some stretches of time is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Pace {
    Hour,
    Day,
    Month,
}

/// One number for each stretch of a time, those with nothing too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bars {
    pub pace: Pace,
    /// When each begins, and its number.
    pub each: Vec<(DateTime, u64)>,
}

impl Bars {
    fn of<S: Step + Into<DateTime>>(pace: Pace, run: &Run<S>, first: S, last: S) -> Self {
        let each = run.each(first..=last);
        Self { pace, each: (0..).zip(each).map(|(nth, count)| (first.on(nth).into(), count)).collect() }
    }

    /// When the highest began, when one stands out: the first of two alike.
    pub fn most(&self) -> Option<(DateTime, u64)> {
        let most = self.each.iter().rev().max_by_key(|(_, count)| *count)?;
        (most.1 > 1).then_some(*most)
    }

    pub fn counts(&self) -> Vec<u64> {
        self.each.iter().map(|(_, count)| *count).collect()
    }
}

impl From<Hour> for DateTime {
    fn from(hour: Hour) -> Self {
        hour.0
    }
}

impl From<Day> for DateTime {
    fn from(day: Day) -> Self {
        day.0.at(0, 0, 0, 0)
    }
}

impl From<Month> for DateTime {
    fn from(month: Month) -> Self {
        month.0.at(0, 0, 0, 0)
    }
}

impl Over<'_> {
    /// Up to so many days are shown by the hour.
    const HOURS: i64 = 2;
    /// The fewest days a life is shown over: one bar is no chart.
    pub const WEEK: usize = 7;

    /// How often anything was read in each hour, day or month, whichever is the shortest that is still told apart.
    pub fn bars(&self) -> Bars {
        if matches!(self.span, Span::Days(_)) && self.span.count() <= Self::HOURS {
            let first = Hour::of(self.first(&self.count.site).into());
            return Bars::of(Pace::Hour, &self.count.hours, first, Hour::of(self.now));
        }
        self.by(&self.count.site)
    }

    /// How often one thing was, by day or by month.
    pub fn by(&self, series: &Series) -> Bars {
        let mut first = self.first(series);
        if self.span == Span::All {
            first = first.min(Day::of(self.now).on(1 - i64::try_from(Self::WEEK).unwrap_or(1)));
        }
        if first >= Count::first(self.now) {
            return Bars::of(Pace::Day, &series.days, first, Day::of(self.now));
        }
        Bars::of(Pace::Month, &series.months, Month::of(first.into()), Month::of(self.now))
    }

    /// How many followed the feed on each day, or at the end of each month.
    pub fn followed(&self) -> Bars {
        let feeds = || self.count.feeds.iter().map(|(_, follow)| follow);
        let today = Day::of(self.now);
        // Before anyone said a number there is none to show, which is not the same as nobody.
        let earliest = feeds().filter_map(Follow::since).min().unwrap_or(today);
        let first = if self.span == Span::All { earliest } else { self.first(&self.count.site).max(earliest) };
        if first >= Count::first(self.now) {
            let days = (0..=today.after(first)).map(|nth| first.on(nth));
            return Bars { pace: Pace::Day, each: days.map(|day| (day.into(), self.follow(day))).collect() };
        }
        let (first, last) = (Month::of(first.into()), Month::of(self.now));
        let many = |month: Month| {
            if month == last { self.follow(today) } else { feeds().filter_map(|follow| follow.during(month)).sum() }
        };
        let months = (0..=last.after(first)).map(|nth| first.on(nth));
        Bars { pace: Pace::Month, each: months.map(|month| (month.into(), many(month))).collect() }
    }

    /// The first day of this time. For all of it that is the first one something was counted on.
    fn first(&self, series: &Series) -> Day {
        match self.span {
            Span::Days(_) => *self.span.steps::<Day>(self.now).start(),
            Span::Months(_) => Day(self.span.steps::<Month>(self.now).start().0),
            Span::All => {
                let known = series.months.iter().next().map(|(month, _)| Day(month.0));
                series
                    .since
                    .filter(|since| known.is_none_or(|known| *since >= known))
                    .or(known)
                    .unwrap_or(Day::of(self.now))
            }
        }
    }
}
