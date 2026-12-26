#[cfg(test)]
mod tests;

use jiff::civil::Date;
use model::{Ending, Media, Path, Problem, Slug, Special, YearLast};

/// What a file is to ink, decided from its name alone. With
/// [`Special`], the one home for ink's naming conventions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Class {
    /// Markdown: a post when its name starts with a date, a page otherwise.
    Writing(Named),
    /// A file whose name means something to ink.
    Special(Special),
    /// Anything else whose name, or a folder above it, starts with `_`: kept off the site.
    Private,
    /// A picture.
    Picture(Media),
    /// Something to take home, sent on as it is.
    File(Media),
}

/// What the name of a writing says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// Its route's last part.
    pub slug: Slug,
    /// The date its name starts with.
    pub date: Option<Date>,
    /// What was odd about the name: a date that is not one.
    pub odd: Option<Problem>,
}

impl Class {
    /// How the stem of a picture for a dark page ends: `boat.dark.png` stands in for `boat.png`.
    const DARK: &'static str = ".dark";

    /// The ends of the names of markdown.
    pub const MARKDOWN: [&'static str; 2] = Media::MARKDOWN;

    /// The picture that the one at `path` stands in for in the dark, when its name says it is such a one.
    #[must_use]
    pub fn light(path: &Path) -> Option<Path> {
        let stem = path.stem();
        let plain = stem.strip_suffix(Self::DARK).filter(|plain| !plain.is_empty())?;
        let ending = path.name().strip_prefix(stem)?;
        path.sibling(&[plain, ending].concat())
    }

    /// What a file is.
    ///
    /// # Errors
    /// Why ink has no use for it.
    pub fn of(path: &Path) -> Result<Self, Problem> {
        if path.parent().is_some_and(|folder| folder.is_private()) {
            return Ok(Self::Private);
        }
        if let Some(special) = Special::of(path) {
            return Ok(Self::Special(special));
        }
        if path.is_private() {
            return Ok(Self::Private);
        }
        let extension = path.extension().unwrap_or_default();
        if let Some(media) = Media::picture(&extension) {
            return Ok(Self::Picture(media));
        }
        if let Some(media) = Media::file(&extension) {
            return Ok(Self::File(media));
        }
        if !Self::MARKDOWN.contains(&extension.as_str()) {
            return Err(Problem::FileKind(Ending::of(&extension)));
        }
        Named::of(path.stem()).map(Self::Writing)
    }
}

impl Named {
    /// How a date is written at the start of a name, its digits as `0`.
    const DATE: &'static str = "0000-00-00";

    /// What it starts with that has the form of a date, and the rest.
    fn cut(stem: &str) -> Option<(&str, &str)> {
        let (head, rest) = stem.split_at_checked(Self::DATE.len())?;
        (Self::dated(head) && (rest.is_empty() || rest.starts_with('-'))).then_some((head, rest))
    }

    /// The name as written, without the date it starts with.
    #[must_use]
    pub fn undated(stem: &str) -> &str {
        let dated = Self::cut(stem).filter(|(head, _)| head.parse::<Date>().is_ok());
        dated.and_then(|(_, rest)| rest.strip_prefix('-')).filter(|rest| !rest.is_empty()).unwrap_or(stem)
    }

    fn of(stem: &str) -> Result<Self, Problem> {
        let cut = Self::cut(stem);
        let rest = cut.map(|(_, rest)| rest);
        let (date, odd) = match cut.map(|(head, _)| (head, head.parse::<Date>())) {
            None => {
                let text = Self::loose(stem).or_else(|| YearLast::opening(stem));
                (None, text.map(|text| Problem::NameDate(text.to_owned())))
            }
            Some((_, Ok(date))) => (Some(date), None),
            Some((head, Err(_))) => (None, Some(Problem::NameDate(head.to_owned()))),
        };
        let words = rest.filter(|rest| date.is_some() && !rest.is_empty()).unwrap_or(stem);
        let slug = words.parse::<Slug>().map_err(|_| Problem::NameEmpty(stem.to_owned()))?;
        Ok(Self { slug, date, odd })
    }

    /// What a name starts with that was meant for a date: `2026-1-5`.
    fn loose(stem: &str) -> Option<&str> {
        let mut parts = stem.splitn(4, '-');
        let mut number = |most: usize| {
            parts.next().filter(|part| (1..=most).contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit()))
        };
        let (year, month, day) = (number(4)?, number(2)?, number(2)?);
        (year.len() == 4).then(|| stem.get(..year.len() + month.len() + day.len() + 2))?
    }

    fn dated(head: &str) -> bool {
        head.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).eq(Self::DATE.chars())
    }
}
