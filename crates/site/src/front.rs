mod cut;
mod draft;
#[cfg(test)]
mod tests;

use jiff::civil::{Date, DateTime};
use jiff::fmt::strtime::BrokenDownTime;
use jiff::tz::TimeZone;
use model::math::Notation;
use model::{Diagnostic, Key, Lang, Look, Misfit, Over, Problem, Value};

use crate::table::{Foreign, Syntax, Table, Toml, Typed, Words, Yaml};
pub use cut::{Cut, Fence, Open};

/// What a writer may say about a file before its text. Every key is optional; ink fills the rest.
#[derive(Debug, Default)]
pub struct Front {
    /// The title, over the first heading and the name.
    pub title: Option<String>,
    /// The date, over the one in the name.
    pub date: Option<Date>,
    /// The day it was last changed.
    pub updated: Option<Date>,
    /// One sentence about it.
    pub description: Option<String>,
    /// Kept off the site while true.
    pub draft: bool,
    /// Tags, as written.
    pub tags: Vec<Typed<String>>,
    /// Old routes that should lead here.
    pub aliases: Vec<Typed<String>>,
    /// The look of this page alone.
    pub look: Option<Look>,
    /// The language of its formulas.
    pub math: Option<Notation>,
    /// The picture shown beside a link to it elsewhere.
    pub image: Option<Typed<String>>,
    /// Whether it opens with a list of its headings; ink decides when it does not say.
    pub contents: Option<bool>,
    /// The series it is a part of.
    pub series: Option<String>,
    /// The language it is written in.
    pub lang: Option<Lang>,
    /// What was wrong with the rest.
    pub notes: Vec<Diagnostic>,
}

/// The day a date names, whatever time it goes on to give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Day(Date);

/// Why a text names no day: it is no date, or one before the year 0, which a feed has no way to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NoDay;

impl Day {
    /// How other programs and people write a day, those that can be read in one way only.
    const FORMS: [&'static str; 8] =
        ["%Y-%m-%d", "%Y/%m/%d", "%B %d, %Y", "%b %d, %Y", "%d %B %Y", "%d %b %Y", "%a, %d %b %Y", "%d.%m.%Y"];

    /// The day a text opens with in one of these forms, when nothing but a time comes after it.
    fn written(text: &str, forms: &[&str]) -> Option<Date> {
        let time = |word: &str| {
            word.trim_matches(['T', 'Z']).bytes().all(|b| b.is_ascii_digit())
                || ["am", "pm", "utc", "gmt"].iter().any(|own| own.eq_ignore_ascii_case(word))
        };
        let text = text.trim();
        forms.iter().find_map(|form| {
            let (read, end) = BrokenDownTime::parse_prefix(form, text).ok()?;
            let rest = text.get(end..)?;
            // `2024-05-061` goes on in the same number.
            let whole = !rest.starts_with(|c: char| c.is_ascii_digit());
            let timed = rest.split(|c: char| !c.is_alphanumeric()).all(time);
            read.to_date().ok().filter(|_| whole && timed)
        })
    }
}

impl std::str::FromStr for Day {
    type Err = NoDay;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let utc = |stamp: jiff::Timestamp| stamp.to_zoned_datetime(TimeZone::UTC).date();
        let date = text.parse::<Date>().or_else(|_| text.parse::<DateTime>().map(DateTime::date));
        let day =
            date.or_else(|_| text.parse().map(utc)).ok().or_else(|| Self::written(text, &Self::FORMS)).ok_or(NoDay)?;
        if day.year() < 0 { Err(NoDay) } else { Ok(Self(day)) }
    }
}

impl Value for Day {
    fn wanted() -> String {
        "a date, like 2026-12-18".to_owned()
    }
}

/// How front matter is read: how much of it, and the keys that mean something in this kind of file.
#[derive(Debug, Clone, Copy)]
pub struct Rules<'a> {
    /// The most bytes of it.
    pub limit: usize,
    /// The keys, [`Key::Draft`] among them.
    pub used: &'a [Key],
}

/// A file cut in two: its front matter, then its text and the line that text starts on.
#[derive(Debug)]
pub struct Split<'a> {
    /// The front matter, empty when there is none, or why it cannot be trusted. It may have said the file is a
    /// draft, so a file without one stays off the site.
    pub front: Result<Front, Diagnostic>,
    /// The text after it.
    pub body: &'a str,
    /// The line the text starts on, counted from 1.
    pub line: usize,
}

impl Front {
    const WORDS: Words =
        Words { misfit: Problem::FrontValue, unknown: Problem::FrontUnknown, idle: |key| Problem::FrontUnused { key } };

    /// Cuts `text` into front matter and body.
    #[must_use]
    pub fn split<'a>(text: &'a str, rules: Rules<'_>) -> Split<'a> {
        match Cut::of(text) {
            None => Split { front: Ok(Self::default()), body: text, line: 1 },
            Some(Ok(Cut { fence, inside, body, opens, line })) => {
                let parse = match fence {
                    Fence::Yaml => Self::parse::<Yaml>,
                    Fence::Toml => Self::parse::<Toml>,
                };
                Split { front: parse(inside, opens, rules), body, line }
            }
            Some(Err(Open { fence, line, columns })) => {
                let note = Diagnostic::on(line, Problem::FrontOpen(fence.map(Fence::text))).within(columns);
                Split { front: Err(note), body: text, line: 1 }
            }
        }
    }

    /// Whether a writing says it is a draft, in any of the ways ink takes for one.
    #[must_use]
    pub fn held(text: &str) -> bool {
        match Self::split(text, Rules { limit: usize::MAX, used: Key::WRITING }).front {
            Ok(front) => front.draft,
            Err(note) => matches!(note.problem, Problem::FrontValue(misfit) if misfit.key == Key::Draft),
        }
    }

    /// The note on a key that is none of ink's and still says that the file is a draft.
    fn withheld(Foreign { name, text, spot }: Foreign<'_>) -> Option<Diagnostic> {
        let misfit =
            || Misfit { key: Key::Draft, text: format!("typed as {name}: {text}"), wanted: draft::wanted(name) };
        draft::meant(name, &text).then(|| spot.note(Problem::FrontValue(misfit())))
    }

    /// Reads what is between the fences, the first of which is on line `opens`.
    fn parse<S: Syntax>(raw: &str, opens: usize, rules: Rules<'_>) -> Result<Self, Diagnostic> {
        if raw.len() > rules.limit {
            return Err(Diagnostic::on(
                opens,
                Problem::FrontBig(Over { size: raw.len().into(), limit: rules.limit.into() }),
            ));
        }
        let mut table = Table::<S>::read(raw, opens + 1, rules.used, &Self::WORDS)
            .map_err(|fault| fault.note(raw, opens + 1, Problem::FrontSyntax))?;
        let draft = match table.flag(Key::Draft) {
            Ok(flag) => flag.is_some_and(|flag| flag.value),
            // A yes in quotes may be a slip, a no in quotes is a no.
            Err(_) if table.word(Key::Draft).is_some_and(|word| draft::answer(&word) == Some(false)) => false,
            Err(note) => return Err(note),
        };
        if let Some(note) = table.foreign().find_map(Self::withheld) {
            return Err(note);
        }
        let contents = table.flag(Key::Contents);
        Ok(Self {
            title: table.value(Key::Title).map(|title| title.value),
            date: table.value::<Day>(Key::Date).map(|day| day.value.0),
            updated: table.value::<Day>(Key::Updated).map(|day| day.value.0),
            description: table.value(Key::Description).map(|description| description.value),
            draft,
            tags: table.list(Key::Tags),
            aliases: table.list(Key::Aliases),
            look: table.value(Key::Look).map(|look| look.value),
            math: table.value(Key::Math).map(|math| math.value),
            image: table.value(Key::Image),
            series: table.value(Key::Series).map(|series| series.value),
            lang: table.value(Key::Lang).map(|lang| lang.value),
            contents: table.noted(contents).map(|contents| contents.value),
            notes: table.finish(),
        })
    }
}
