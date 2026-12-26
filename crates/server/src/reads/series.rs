use jiff::ToSpan as _;
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

use super::few::Weigh;
use super::run::{Day, Month, Run, Step as _};
use super::span::Span;

/// How often one thing happened: in all, on each of the last days, and in every month.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    /// The first day it did.
    pub since: Option<Day>,
    /// In all.
    pub all: u64,
    /// The day it happened most, and how often.
    pub best: Option<(Day, u64)>,
    pub days: Run<Day>,
    pub months: Run<Month>,
}

impl Series {
    /// It happened once.
    pub fn note(&mut self, now: DateTime) {
        let day = Day::of(now);
        self.since.get_or_insert(day);
        self.all = self.all.saturating_add(1);
        self.days.add(day, 1);
        self.months.add(Month::of(now), 1);
    }

    /// How often it happened in this time.
    pub fn over(&self, span: Span, now: DateTime) -> u64 {
        match span {
            Span::Days(_) => self.days.sum(span.steps(now)),
            Span::Months(_) => self.months.sum(span.steps(now)),
            Span::All => self.all,
        }
    }

    /// How often in as much time right before, up to the same day of its last month as far as days are told apart.
    pub fn before(&self, span: Span, now: DateTime) -> u64 {
        let Some(past) = span.past(now) else { return 0 };
        match span {
            Span::Days(_) => self.days.sum(span.steps(past)),
            Span::Months(_) => {
                let last = Month::of(past).on(1).0.saturating_sub(1.day());
                self.months.sum(span.steps(past)).saturating_sub(self.days.sum(Day::of(past).on(1)..=Day(last)))
            }
            Span::All => 0,
        }
    }
}

impl Weigh for Series {
    fn weight(&self, now: DateTime) -> (u64, u64) {
        (self.over(Span::default(), now), self.all)
    }

    fn last(&self, by: Day) -> Option<Day> {
        self.days.iter().rev().map(|(day, _)| day).find(|day| *day <= by)
    }

    fn merge(&mut self, other: &Self) {
        self.since = [self.since, other.since].into_iter().flatten().min();
        self.all = self.all.saturating_add(other.all);
        self.days.merge(&other.days);
        self.months.merge(&other.months);
        let days = other.days.iter().map(|(day, _)| (day, self.days.sum(day..=day)));
        // Of two days alike the first stays the best.
        for (day, count) in days.chain(other.best) {
            if self.best.is_none_or(|(_, best)| count > best) {
                self.best = Some((day, count));
            }
        }
    }

    fn trim(&mut self, now: DateTime) {
        self.days.trim(Day::of(now));
    }
}
