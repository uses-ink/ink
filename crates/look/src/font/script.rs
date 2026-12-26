use std::fmt;
use std::ops::RangeInclusive;

use unspliced::Class;

use crate::sheet::quiet::look;

/// The characters of one of the files of a typeface, from the least to the most a page needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Script {
    /// English, its punctuation and the signs it is written with most.
    English,
    /// English and its neighbours, punctuation, arrows and signs.
    Latin,
    /// The other Latin letters, Greek, Cyrillic, Vietnamese.
    Rest,
}

impl Script {
    /// The characters, in order.
    const fn ranges(self) -> &'static [RangeInclusive<char>] {
        match self {
            Self::English => &[
                '\u{0}'..='\u{7e}',
                '\u{a0}'..='\u{a0}',
                '\u{a3}'..='\u{a3}',
                '\u{a9}'..='\u{a9}',
                '\u{ab}'..='\u{ab}',
                '\u{b0}'..='\u{b0}',
                '\u{b7}'..='\u{b7}',
                '\u{bb}'..='\u{bb}',
                '\u{d7}'..='\u{d7}',
                '\u{2011}'..='\u{2011}',
                '\u{2013}'..='\u{2014}',
                '\u{2018}'..='\u{2019}',
                '\u{201c}'..='\u{201d}',
                '\u{2022}'..='\u{2022}',
                '\u{2026}'..='\u{2026}',
                '\u{20ac}'..='\u{20ac}',
                '\u{2122}'..='\u{2122}',
                '\u{2190}'..='\u{2190}',
                '\u{2192}'..='\u{2192}',
                '\u{2212}'..='\u{2212}',
            ],
            Self::Latin => &[
                '\u{0}'..='\u{ff}',
                '\u{131}'..='\u{131}',
                '\u{152}'..='\u{153}',
                '\u{2bb}'..='\u{2bc}',
                '\u{2c6}'..='\u{2c6}',
                '\u{2da}'..='\u{2da}',
                '\u{2dc}'..='\u{2dc}',
                '\u{2000}'..='\u{2bff}',
                '\u{feff}'..='\u{feff}',
                '\u{fffd}'..='\u{fffd}',
            ],
            Self::Rest => &[
                '\u{100}'..='\u{130}',
                '\u{132}'..='\u{151}',
                '\u{154}'..='\u{2ba}',
                '\u{2bd}'..='\u{2c5}',
                '\u{2c7}'..='\u{2d9}',
                '\u{2db}'..='\u{2db}',
                '\u{2dd}'..='\u{52f}',
                '\u{1d00}'..='\u{1fff}',
            ],
        }
    }

    fn has(self, sign: char) -> bool {
        self.ranges().iter().any(|range| range.contains(&sign))
    }

    /// The least that has every character of a text which any of them has.
    #[must_use]
    pub fn of(text: &str) -> Self {
        let mut least = Self::English;
        for sign in text.chars().filter(|sign| !sign.is_ascii()) {
            if Self::Rest.has(sign) {
                return Self::Rest;
            }
            if Self::Latin.has(sign) && !Self::English.has(sign) {
                least = Self::Latin;
            }
        }
        least
    }

    /// Has a page name no font that it needs nothing of: for a sign that none has, like an emoji, a browser loads each it
    /// is told of. A page of `Rest` needs all that a sheet names.
    #[must_use]
    pub fn class(self) -> Option<Class> {
        match self {
            Self::English => Some(look::ENGLISH),
            Self::Latin => Some(look::LATIN),
            Self::Rest => None,
        }
    }
}

/// As hexadecimal code points and ranges of them.
impl fmt::Display for Script {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, range) in self.ranges().iter().enumerate() {
            let comma = if n == 0 { "" } else { "," };
            write!(out, "{comma}{:X}-{:X}", u32::from(*range.start()), u32::from(*range.end()))?;
        }
        Ok(())
    }
}
