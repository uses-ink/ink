//! The words ink itself adds to a page, in the languages it has them in. Each language is one [`Words`], so one that
//! lacks a word does not compile.

mod brazilian;
mod dutch;
mod english;
mod french;
mod german;
mod italian;
mod portuguese;
mod spanish;
#[cfg(test)]
mod tests;

use icu_locale::LanguageIdentifier;
use jiff::civil::Date;
use model::Lang;

/// A language ink has its words in.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    strum::EnumString,
    strum::VariantArray,
    strum::Display,
    strum::IntoStaticStr,
)]
pub enum Tongue {
    #[strum(serialize = "en")]
    English,
    #[strum(serialize = "fr")]
    French,
    #[strum(serialize = "de")]
    German,
    #[strum(serialize = "es")]
    Spanish,
    #[strum(serialize = "it")]
    Italian,
    #[strum(serialize = "pt")]
    Portuguese,
    #[strum(serialize = "pt-BR")]
    Brazilian,
    #[strum(serialize = "nl")]
    Dutch,
}

/// How a day is written.
#[derive(Debug, Clone, Copy)]
pub enum Calendar {
    /// With the names of its months, in full and cut short.
    Named {
        months: &'static [&'static str; 12],
        short: &'static [&'static str; 12],
        /// The whole day, from the day of the month, the month and the year.
        full: fn(i8, &str, i16) -> String,
        /// The day without its year.
        brief: fn(i8, &str) -> String,
    },
    /// As `2026-12-18`, which anyone reads.
    Iso,
}

/// Every word ink puts on a page, in one language.
#[derive(Debug, Clone, Copy)]
pub struct Words {
    pub tongue: Tongue,
    pub calendar: Calendar,
    pub posts: &'static str,
    pub tags: &'static str,
    pub all_tags: &'static str,
    /// What stands before the tags of a post.
    pub tagged: &'static str,
    pub empty: &'static str,
    pub missing: &'static str,
    pub no_page: &'static str,
    pub home: &'static str,
    pub newest: &'static str,
    pub newer: &'static str,
    pub older: &'static str,
    pub previous_part: &'static str,
    pub next_part: &'static str,
    pub contents: &'static str,
    /// Leads past the list of headings.
    pub leap: &'static str,
    /// What the page a site is searched on is called, its field and its button too.
    pub search: &'static str,
    /// What stands before how many pages have the words only inside other words.
    pub inside: &'static str,
    /// What is said when too many search at once.
    pub busy: &'static str,
    pub anchor: &'static str,
    pub back: &'static str,
    pub draft: &'static str,
    /// What a link to a draft is shown as, in place of what is in it: `a draft, from wren`.
    pub draft_from: fn(&str) -> String,
    /// What stands before the day a writing was last changed.
    pub updated: &'static str,
    pub note: &'static str,
    pub tip: &'static str,
    pub important: &'static str,
    pub warning: &'static str,
    pub caution: &'static str,
    /// What stands before `ink` in the line that says what made a page.
    pub credit: &'static str,
    pub moved: &'static str,
    pub moved_to: &'static str,
    /// What leads to the page where readers sign up to get posts by mail.
    pub by_mail: &'static str,
    /// What starts a mail to the writer, under a writing.
    pub reply: &'static str,
    /// What a person who opens the feed in a browser is told.
    pub feed: &'static str,
    /// What a table, a block of code and a formula are called, to who cannot see them: each can be scrolled.
    pub table: &'static str,
    pub code: &'static str,
    pub formula: &'static str,
    /// What the menu, the ways to other writings and the list of a folder are called.
    pub menu: &'static str,
    pub nearby: &'static str,
    /// What the line of years under a long list is called.
    pub years: &'static str,
    pub sections: &'static str,
    /// `3 pages`.
    pub pages: fn(usize) -> String,
    /// `The first 50 of 212. Add a word.`
    pub first: fn(usize, usize) -> String,
    /// That a search looked at only so many of all pages.
    pub looked: fn(usize, usize) -> String,
    /// `Nothing found for "brakcet".`
    pub none: fn(&str) -> String,
    /// `Page 2`.
    pub page: fn(usize) -> String,
    /// `Posts, page 2`.
    pub titled: fn(&str, usize) -> String,
    /// What one picture of a folder is, to who cannot see it: `photo 12 of 58`.
    pub photo: fn(usize, usize) -> String,
    /// `3 min read`.
    pub minutes: fn(usize) -> String,
    /// `Part 2 of 3 in Bread`.
    pub part: fn(usize, usize, &str) -> String,
    /// What the number that leads to a footnote is called.
    pub noted: fn(usize) -> String,
    /// What the way back from a footnote is called.
    pub cited: fn(usize) -> String,
}

impl Words {
    /// Those for pages whose language ink does not speak: English words, and days as anyone reads them.
    const FOREIGN: Self = Self { calendar: Calendar::Iso, ..english::WORDS };

    /// Those for a page in `lang`; English for a page that names none.
    #[must_use]
    pub fn of(lang: Option<&Lang>) -> &'static Self {
        let Some(lang) = lang else { return &english::WORDS };
        let tag = LanguageIdentifier::try_from_str(lang.as_str()).ok();
        let brazil = tag.as_ref().and_then(|tag| tag.region).is_some_and(|region| region.as_str() == "BR");
        match tag.and_then(|tag| tag.language.as_str().parse().ok()) {
            Some(Tongue::Portuguese) if brazil => &brazilian::WORDS,
            Some(tongue) => Self::spoken(tongue),
            None => const { &Self::FOREIGN },
        }
    }

    /// Those of a language ink speaks.
    #[must_use]
    pub const fn spoken(tongue: Tongue) -> &'static Self {
        match tongue {
            Tongue::English => &english::WORDS,
            Tongue::French => &french::WORDS,
            Tongue::German => &german::WORDS,
            Tongue::Spanish => &spanish::WORDS,
            Tongue::Italian => &italian::WORDS,
            Tongue::Portuguese => &portuguese::WORDS,
            Tongue::Brazilian => &brazilian::WORDS,
            Tongue::Dutch => &dutch::WORDS,
        }
    }

    /// Whether these are words of `lang`.
    pub fn speaks(&self, lang: &Lang) -> bool {
        let theirs = Self::of(Some(lang));
        // Those of a language ink lacks are English, with days as numbers.
        theirs.key() == self.key() && matches!(theirs.calendar, Calendar::Named { .. })
    }

    /// All that tells them from others, for what holds on to a page drawn with them.
    pub fn key(&self) -> (Tongue, bool) {
        (self.tongue, matches!(self.calendar, Calendar::Iso))
    }

    /// A day, in full.
    pub fn day(&self, date: Date) -> String {
        match self.calendar {
            Calendar::Named { months, full, .. } => full(date.day(), Self::month(months, date), date.year()),
            Calendar::Iso => date.to_string(),
        }
    }

    /// A day in a list, whose year heads it.
    pub fn brief(&self, date: Date) -> String {
        match self.calendar {
            Calendar::Named { short, brief, .. } => brief(date.day(), Self::month(short, date)),
            Calendar::Iso => date.strftime("%m-%d").to_string(),
        }
    }

    fn month(names: &[&'static str; 12], date: Date) -> &'static str {
        let at = usize::from(date.month().unsigned_abs()).saturating_sub(1);
        names.get(at).copied().unwrap_or_default()
    }
}
