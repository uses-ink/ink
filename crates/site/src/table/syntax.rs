use std::ops::Range;

use model::{Excerpt, Problem, Reason};
use serde::de::{Deserialize, DeserializeOwned, Deserializer};
use serde_saphyr::{Location, MessageFormatter, UserMessageFormatter};

use crate::markdown::Lines;

/// A way to type a table: how it is parsed, and how its parser says where each part of it is.
pub trait Syntax {
    /// Parses `text`.
    ///
    /// # Errors
    /// Why it does not parse, and where.
    fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Fault>;

    /// Reads one value, where it stands in the text and where it was typed.
    ///
    /// # Errors
    /// When the value is not a `T`.
    fn place<'de, D: Deserializer<'de>, T: Deserialize<'de>>(source: D) -> Result<(T, Spread), D::Error>;
}

/// The bytes of the text one value has to do with. Only an alias of YAML has them apart: `title: *year` stands
/// here, and was typed where `&year 2026` is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spread {
    /// Where the value stands.
    pub stands: Range<usize>,
    /// Where it was typed.
    pub typed: Range<usize>,
}

/// YAML.
pub enum Yaml {}

/// TOML.
pub enum Toml {}

/// Why a table does not parse, and the bytes that say so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Where.
    pub at: Range<usize>,
    /// What the parser says.
    pub reason: Reason,
}

impl Fault {
    /// The note on it, in a text whose first line is line `first` of its file.
    pub fn note(self, text: &str, first: usize, problem: fn(Reason) -> Problem) -> model::Diagnostic {
        Lines::new(text, first).spot(self.at).note(problem(self.reason))
    }

    /// The place itself, for an error about the whole of `text`, the file called `origin`.
    pub fn excerpt(self, origin: &impl ToString, text: &str) -> Excerpt {
        Excerpt { origin: origin.to_string(), text: text.to_owned(), span: self.at, label: self.reason.to_string() }
    }
}

impl Syntax for Yaml {
    fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Fault> {
        serde_saphyr::from_str(text).map_err(|error| {
            // A syntax error says where in characters only.
            let byte = |at: u64| usize::try_from(at).ok().and_then(|at| text.char_indices().nth(at)).map(|(at, _)| at);
            let span = error.location().map(|at| at.span());
            let start = span.and_then(|span| byte(span.offset())).unwrap_or(text.len());
            let end = span.and_then(|span| byte(span.offset() + span.len())).unwrap_or(text.len());
            let reason = Reason::of(UserMessageFormatter.format_message(error.without_snippet()));
            Fault { at: start..end.max(start), reason }
        })
    }

    fn place<'de, D: Deserializer<'de>, T: Deserialize<'de>>(source: D) -> Result<(T, Spread), D::Error> {
        let placed = serde_saphyr::Spanned::<T>::deserialize(source)?;
        let bytes = |at: Location| {
            let (at, len) = at.span().byte_offset().zip(at.span().byte_len())?;
            let (at, len) = (usize::try_from(at).ok()?, usize::try_from(len).ok()?);
            Some(at..at + len)
        };
        let spread = Spread {
            stands: bytes(placed.referenced).unwrap_or_default(),
            typed: bytes(placed.defined).unwrap_or_default(),
        };
        Ok((placed.value, spread))
    }
}

impl Syntax for Toml {
    fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Fault> {
        toml::from_str(text).map_err(|error| Fault {
            at: error.span().unwrap_or(text.len()..text.len()),
            reason: Reason::of(error.message()),
        })
    }

    fn place<'de, D: Deserializer<'de>, T: Deserialize<'de>>(source: D) -> Result<(T, Spread), D::Error> {
        let placed = toml::Spanned::<T>::deserialize(source)?;
        let at = placed.span();
        Ok((placed.into_inner(), Spread { stands: at.clone(), typed: at }))
    }
}
