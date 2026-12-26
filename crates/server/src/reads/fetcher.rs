use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::ascii::dec_uint;
use winnow::combinator::{alt, eof, opt, peek, preceded, repeat_till, separated, terminated};
use winnow::token::{any, one_of, take_until, take_while};
use winnow::{Parser, Result};

use super::few::Weigh;
use super::run::{Day, Month, Run, Step as _};
use super::span::Span;

/// A program that fetches a feed for many people, by the name it gives itself: `Feedly`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, SerializeDisplay, DeserializeFromStr, derive_more::Display)]
pub struct Fetcher(String);

/// For how many people it fetches: on each day the last number it said that day, and in each month the last of that.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    pub days: Run<Day>,
    pub months: Run<Month>,
}

/// The text is no name of a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("that is no name of a program")]
pub struct FetcherError;

impl std::str::FromStr for Fetcher {
    type Err = FetcherError;

    fn from_str(text: &str) -> std::result::Result<Self, FetcherError> {
        let whole = terminated(name, eof).parse(text).map_err(|_| FetcherError)?;
        (whole.len() <= Self::MOST).then(|| Self(whole.to_owned())).ok_or(FetcherError)
    }
}

impl Fetcher {
    /// The longest name that is kept: none that is real comes near.
    const MOST: usize = 40;

    /// Who asks, and for how many, when it says both: `Feedly/1.0 (+http://...; 12 subscribers; ...)`.
    pub fn read(agent: &str) -> Option<(Self, u32)> {
        let browser = preceded((take_until(0.., "(compatible; "), "(compatible; "), name);
        let (name, many) = (alt((browser, name)), many).parse_next(&mut &*agent).ok()?;
        // For nobody is nothing to count.
        (many > 0).then(|| Some((name.parse().ok()?, many)))?
    }
}

/// Up to three words, so that it is a name and no message, before the first that has anything but letters, digits, `.` and `_` in it, or a version behind it.
fn name<'a>(from: &mut &'a str) -> Result<&'a str> {
    let letters = take_while(1.., |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_'));
    let word = terminated(letters, peek(alt((one_of([' ', '/', ';', ')']).void(), eof.void()))));
    separated::<_, _, (), _, _, _, _>(1..=3, word, ' ').take().parse_next(from)
}

/// The number before the first `subscribers` or `readers`: no standard asks for these words, services say them by custom.
fn many(from: &mut &str) -> Result<u32> {
    let said = (dec_uint, ' ', alt(("subscriber", "reader")), opt('s')).map(|(many, ..)| many);
    // A number that begins in the middle of a word is none.
    let apart = preceded(one_of([' ', ';', '(', ':', ',']), said);
    repeat_till::<_, _, (), _, _, _, _>(0.., any, apart).map(|((), many)| many).parse_next(from)
}

impl Follow {
    pub fn note(&mut self, now: DateTime, many: u32) {
        self.days.put(Day::of(now), many.into());
        self.months.put(Month::of(now), many.into());
    }

    /// The first day it asked, or the first of that month once the day is not told apart any more.
    pub fn since(&self) -> Option<Day> {
        let month = self.months.iter().next().map(|(month, _)| month)?;
        let day = self.days.iter().next().map(|(day, _)| day);
        Some(day.filter(|day| Month::of(day.0.at(0, 0, 0, 0)) == month).unwrap_or(Day(month.0)))
    }

    /// The last number it said in the 30 days up to that one; `None` when it did not ask any more.
    pub fn on(&self, day: Day) -> Option<u64> {
        let lately = Span::default().steps(day.0.at(0, 0, 0, 0));
        self.days.iter().rev().find(|(day, _)| lately.contains(day)).map(|(_, many)| many)
    }

    /// The last number it said that month.
    pub fn during(&self, month: Month) -> Option<u64> {
        self.months.iter().find(|(at, _)| *at == month).map(|(_, many)| many)
    }
}

/// One that asks day after day is worth more than one that came once, whatever number it says.
impl Weigh for Follow {
    fn weight(&self, now: DateTime) -> (u64, u64) {
        let lately = Span::default().steps::<Day>(now);
        let count = |days: usize| u64::try_from(days).unwrap_or(u64::MAX);
        (count(self.days.iter().filter(|(day, _)| lately.contains(day)).count()), count(self.days.iter().count()))
    }

    fn last(&self, by: Day) -> Option<Day> {
        self.days.iter().rev().map(|(day, _)| day).find(|day| *day <= by)
    }

    fn merge(&mut self, other: &Self) {
        other.days.iter().for_each(|(day, many)| self.days.put(day, many));
        other.months.iter().for_each(|(month, many)| self.months.put(month, many));
    }

    fn trim(&mut self, now: DateTime) {
        self.days.trim(Day::of(now));
    }
}

#[cfg(test)]
mod tests {
    use super::Fetcher;

    #[test]
    fn a_service_says_who_it_is_and_for_how_many_it_asks() {
        let read = |agent: &str| Fetcher::read(agent).map(|(name, many)| (name.to_string(), many));
        for (agent, name, many) in [
            ("Feedly/1.0 (+http://www.feedly.com/fetcher.html; 12 subscribers; like FeedFetcher-Google)", "Feedly", 12),
            ("Feedbin feed-id:1234 - 5 subscribers", "Feedbin", 5),
            ("NewsBlur Feed Fetcher - 1 subscriber - http://www.newsblur.com/site/1/x", "NewsBlur Feed Fetcher", 1),
            ("ink says pay at evil.test/1 (3 subscribers)", "ink says pay", 3),
            ("Mozilla/5.0 (compatible; BazQux/2.4; +https://bazqux.com/fetcher; 3 subscribers)", "BazQux", 3),
            ("inoreader.com/1.0 (+http://www.inoreader.com/feed-fetcher; 7 readers)", "inoreader.com", 7),
        ] {
            assert_eq!(read(agent), Some((name.to_owned(), many)), "{agent}");
        }
        for agent in [
            "Mozilla/5.0 (compatible; Miniflux/2.2.0; +https://miniflux.app)",
            "x12 subscribers",
            "Feedly/1.0 (0 subscribers)",
            "Feedly/1.0 (99999999999 subscribers)",
            "\u{1b}[31m 3 subscribers",
            "",
        ] {
            assert_eq!(read(agent), None, "{agent}");
        }
        assert_eq!(read(&format!("{} (3 subscribers)", "a".repeat(41))), None);
    }
}
