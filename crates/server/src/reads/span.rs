use std::fmt;
use std::num::NonZeroU16;
use std::ops::RangeInclusive;
use std::str::FromStr;

use jiff::ToSpan as _;
use jiff::civil::DateTime;
use winnow::Parser as _;
use winnow::ascii::dec_uint;
use winnow::combinator::alt;

use super::run::{Day, Step};

/// How far back one looks. What runs now counts as one of it: three days are today and the two before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    Days(NonZeroU16),
    Months(NonZeroU16),
    /// Since there was something to count.
    All,
}

/// The text is no such time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanError {
    /// It is something else.
    Other,
    /// So many days are not told apart any more.
    Long,
}

/// A month, as people say it who mean the last few weeks.
impl Default for Span {
    fn default() -> Self {
        Self::days(30)
    }
}

impl Span {
    /// The longest time there is a use for: more months than anything here has been counted.
    const MONTHS: u16 = 1200;

    /// Those one goes through with a key, each with the word for it and how it is typed for short.
    pub fn round() -> [(Self, &'static str, &'static str); 5] {
        let [week, month, quarter] = [7, 30, 90].map(Self::days);
        [
            (week, "week", "7d"),
            (month, "month", "30d"),
            (quarter, "quarter", "90d"),
            (Self::year(), "year", "12m"),
            (Self::All, "all", "all"),
        ]
    }

    pub fn year() -> Self {
        NonZeroU16::new(12).map_or(Self::All, Self::Months)
    }

    /// The one after it there, and how it is typed.
    pub fn next(self) -> (Self, &'static str) {
        let round = Self::round();
        let after = round.iter().skip_while(|(span, ..)| *span != self).nth(1);
        after.or(round.first()).map_or((Self::All, "all"), |(span, _, typed)| (*span, *typed))
    }

    const fn days(count: u16) -> Self {
        match NonZeroU16::new(count) {
            Some(count) => Self::Days(count),
            None => Self::All,
        }
    }

    /// How many of its steps it holds.
    pub fn count(self) -> i64 {
        match self {
            Self::Days(count) | Self::Months(count) => count.get().into(),
            Self::All => 0,
        }
    }

    /// The days or months that are in it by now.
    pub fn steps<S: Step>(self, now: DateTime) -> RangeInclusive<S> {
        let last = S::of(now);
        last.on(1 - self.count())..=last
    }

    /// The same moment one such time ago.
    pub fn past(self, now: DateTime) -> Option<DateTime> {
        match self {
            Self::Days(count) => now.checked_sub(i64::from(count.get()).days()).ok(),
            Self::Months(count) => now.checked_sub(i64::from(count.get()).months()).ok(),
            Self::All => None,
        }
    }
}

impl FromStr for Span {
    type Err = SpanError;

    fn from_str(text: &str) -> Result<Self, SpanError> {
        if let Some((span, ..)) = Self::round().into_iter().find(|(_, name, _)| *name == text) {
            return Ok(span);
        }
        let read = (dec_uint::<_, u16, winnow::error::ContextError>, alt(("d", "m", ""))).parse(text);
        let (count, unit) = read.map_err(|_| SpanError::Other)?;
        let count = NonZeroU16::new(count).ok_or(SpanError::Other)?;
        match unit {
            "m" if count.get() <= Self::MONTHS => Ok(Self::Months(count)),
            "m" => Err(SpanError::Other),
            _ if Day::KEPT.is_none_or(|kept| usize::from(count.get()) <= kept) => Ok(Self::Days(count)),
            _ => Err(SpanError::Long),
        }
    }
}

/// As it is typed.
impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Days(count) => write!(f, "{count}d"),
            Self::Months(count) => write!(f, "{count}m"),
            Self::All => f.write_str("all"),
        }
    }
}

impl Span {
    /// When that is, behind what happened then: `in 7 days`.
    pub fn says(self) -> String {
        match self {
            Self::Days(NonZeroU16::MIN) => "today".to_owned(),
            Self::Days(count) => format!("in {count} days"),
            Self::Months(NonZeroU16::MIN) => "this month".to_owned(),
            Self::Months(count) => format!("in {count} months"),
            Self::All => "in all".to_owned(),
        }
    }

    /// The same of the time before it, which ends where this one stands now.
    pub fn earlier(self) -> String {
        match self {
            Self::Days(NonZeroU16::MIN) => "yesterday by now".to_owned(),
            Self::Days(count) => format!("in the {count} days before"),
            Self::Months(NonZeroU16::MIN) => "last month by now".to_owned(),
            Self::Months(count) => format!("in the {count} months before"),
            Self::All => "before".to_owned(),
        }
    }
}
