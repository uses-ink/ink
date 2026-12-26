use std::ops::Range;

use model::{Curly, Excerpt, Problem, Reason};
use serde::de::{Deserialize, DeserializeOwned, Deserializer};
use serde_saphyr::{Location, MessageFormatter, UserMessageFormatter};
use toml_parser::lexer::TokenKind;

use crate::markdown::Lines;

/// A way to type a table: how it is parsed, and how its parser says where each part of it is.
pub trait Syntax {
    /// What stands between a key and its value.
    const AFTER: &'static str;

    /// Whether byte `at` of `text` is inside a string, so that what is written there is its own.
    fn quoted(_text: &str, _at: usize) -> bool {
        false
    }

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
    /// One found by a parser: where the line it is on has a curly quote for a value, that says more than the parser.
    fn found<S: Syntax>(text: &str, at: Range<usize>, said: impl FnOnce() -> Reason) -> Self {
        let above = text.get(..at.start).unwrap_or_default();
        let start = above.rfind('\n').map_or(0, |end| end + 1);
        let line = text.get(start..).and_then(|rest| rest.lines().next());
        let line = line.filter(|_| !S::quoted(text, start));
        let reason = line.and_then(|line| Curly::on(line, S::AFTER)).map_or_else(said, Reason::of);
        Self { at, reason }
    }

    /// The note on it, in a text whose first line is line `first` of its file.
    pub fn note(self, text: &str, first: usize, problem: fn(Reason) -> Problem) -> model::Diagnostic {
        Lines::new(text, first).spot(self.at).note(problem(self.reason))
    }

    /// The place itself, for an error about the whole of `text`, the file called `origin`.
    pub fn excerpt(self, origin: &impl ToString, text: &str) -> Excerpt {
        Excerpt { origin: origin.to_string(), text: text.to_owned(), span: self.at, label: self.reason.to_string() }
    }
}

impl Toml {
    /// Where to point for what the parser found `at`: a string of several lines that nobody closed is shown where it
    /// opens, and what is said of an empty line at the end, at the last thing written.
    fn written(text: &str, at: Range<usize>) -> Range<usize> {
        if let Some(opens) = Self::unclosed(text).filter(|opens| opens.start <= at.start) {
            return opens;
        }
        let start = text.get(..at.start).and_then(|above| above.rfind('\n')).map_or(0, |end| end + 1);
        let line = text.get(start..).and_then(|rest| rest.lines().next()).unwrap_or_default();
        let last = text.trim_end().char_indices().next_back();
        match last {
            Some((last, c)) if line.trim().is_empty() && last < at.start => last..last + c.len_utf8(),
            _ => at,
        }
    }

    /// The quotes that open a string of several lines which goes on to the end of the text.
    fn unclosed(text: &str) -> Option<Range<usize>> {
        toml_parser::Source::new(text).lex().find_map(|token| {
            let quotes = match token.kind() {
                TokenKind::MlBasicString => "\"\"\"",
                TokenKind::MlLiteralString => "'''",
                _ => return None,
            };
            let span = token.span();
            let string = text.get(span.start()..span.end())?;
            let closed = string.len() >= 2 * quotes.len() && string.ends_with(quotes);
            (span.end() == text.len() && !closed).then(|| span.start()..span.start() + quotes.len())
        })
    }
}

impl Syntax for Yaml {
    const AFTER: &'static str = ": ";

    fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Fault> {
        serde_saphyr::from_str(text).map_err(|error| {
            // A syntax error says where in characters only.
            let byte = |at: u64| usize::try_from(at).ok().and_then(|at| text.char_indices().nth(at)).map(|(at, _)| at);
            let span = error.location().map(|at| at.span());
            let start = span.and_then(|span| byte(span.offset())).unwrap_or(text.len());
            let end = span.and_then(|span| byte(span.offset() + span.len())).unwrap_or(text.len());
            let said = || Reason::of(UserMessageFormatter.format_message(error.without_snippet()));
            Fault::found::<Self>(text, start..end.max(start), said)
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
    const AFTER: &'static str = "=";

    fn quoted(text: &str, at: usize) -> bool {
        toml_parser::Source::new(text).lex().any(|token| {
            let span = token.span();
            matches!(token.kind(), TokenKind::MlBasicString | TokenKind::MlLiteralString)
                && span.start() < at
                && at < span.end()
        })
    }

    fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Fault> {
        toml::from_str(text).map_err(|error| {
            let at = error.span().unwrap_or(text.len()..text.len());
            Fault::found::<Self>(text, Self::written(text, at), || Reason::of(error.message()))
        })
    }

    fn place<'de, D: Deserializer<'de>, T: Deserialize<'de>>(source: D) -> Result<(T, Spread), D::Error> {
        let placed = toml::Spanned::<T>::deserialize(source)?;
        let at = placed.span();
        Ok((placed.into_inner(), Spread { stands: at.clone(), typed: at }))
    }
}
