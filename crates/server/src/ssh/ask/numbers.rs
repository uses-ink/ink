use model::Place;

use super::Denied;
use crate::reads::{Span, SpanError};

/// What a writer wants to know of how they are read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Numbers {
    pub of: Of,
    /// How far back, when they said.
    pub span: Option<Span>,
    pub form: Form,
}

/// Of what.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Of {
    /// The site, the first of each part.
    #[default]
    Site,
    /// `stats from`
    One(Part),
    /// `stats /hi/`, or the file it is made from: `stats hi.md`.
    Page(Place),
}

/// What more there is to see of a site than fits a screen.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::IntoStaticStr, strum::VariantArray,
)]
#[strum(serialize_all = "lowercase")]
pub enum Part {
    /// Every page that was read.
    Pages,
    /// Where readers came from.
    From,
    /// Who follows the feed.
    Feed,
    /// Addresses that lead nowhere.
    Lost,
}

/// How it is told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, strum::EnumString)]
pub enum Form {
    /// For someone to read.
    #[default]
    #[strum(disabled)]
    Page,
    /// For a program, as a table.
    #[strum(serialize = "--csv")]
    Csv,
}

impl Numbers {
    /// Reads what comes after `stats`, in any order.
    ///
    /// # Errors
    /// When it is mistyped.
    pub fn read(words: &str) -> Result<Self, Denied> {
        let mut numbers = Self::default();
        for word in shlex::split(words).ok_or(Denied::Quote)? {
            if let Ok(form) = word.parse() {
                numbers.form = form;
            } else if let (Ok(part), Of::Site) = (word.parse(), &numbers.of) {
                numbers.of = Of::One(part);
            } else if let (true, Of::Site) = (word.contains(['/', '.']), &numbers.of) {
                numbers.of = Of::Page(Place::typed(&word)?);
            } else {
                numbers.span = Some(word.parse().map_err(|error| match error {
                    SpanError::Long => Denied::Days,
                    SpanError::Other => Denied::Stats(word.clone()),
                })?);
            }
        }
        Ok(numbers)
    }
}

#[cfg(test)]
mod tests {
    use model::Place;

    use super::{Denied, Form, Numbers, Of, Part};

    #[test]
    fn numbers_are_asked_for_by_page_part_and_time_in_any_order() {
        let read = |words: &str| Numbers::read(words).map(|it| (it.of, it.span.map(|span| span.to_string()), it.form));
        let page = |name: &str| Of::Page(Place::typed(name).unwrap());
        let span = |text: &str| Some(text.to_owned());
        assert_eq!(read(""), Ok((Of::Site, None, Form::Page)));
        assert_eq!(read("90d"), Ok((Of::Site, span("90d"), Form::Page)));
        assert_eq!(read("90 lost"), Ok((Of::One(Part::Lost), span("90d"), Form::Page)));
        assert_eq!(read("year /hi/ --csv"), Ok((page("/hi/"), span("12m"), Form::Csv)));
        assert_eq!(read("--csv 'my post.md' all"), Ok((page("my post.md"), span("all"), Form::Csv)));
        assert_eq!(read("/"), Ok((Of::Page(Place::Root), None, Form::Page)));
        for wrong in ["hi", "0", "0d", "9000m", "--xml", "pages from", "/a/ /b/", "3w", "-1"] {
            assert!(matches!(read(wrong), Err(Denied::Stats(_))), "{wrong}");
        }
        assert_eq!((read("181d"), read("'")), (Err(Denied::Days), Err(Denied::Quote)));
        let says = "stats has no pagse: say a page, or pages, from, feed or lost, and a time: 7d 30d 90d 12m all";
        assert_eq!(read("7d pagse").unwrap_err().to_string(), says);
    }
}
