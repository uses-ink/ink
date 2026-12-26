use html5gum::Token;

use super::film::Film;
use super::part::Part;
use super::{Given, tokens};
use crate::body::mark::fence;
use crate::body::turn::Target;

/// What goes on both sides of words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Around {
    /// A mark, and the tag that says the same where markdown would take the mark for a sign.
    Mark(&'static str, &'static str),
    /// Only such a tag: a small sign is mostly a part of a word, and there markdown knows no mark for it.
    Tag(&'static str),
    /// Those of a link.
    Link(To),
    /// Those of code.
    Code,
    /// Those of what somebody said.
    Quote,
    /// Nothing: it is read again when all of it is there.
    Whole,
}

/// Where a link leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct To {
    pub place: String,
    pub title: String,
}

impl To {
    /// The link when there is nothing in it to point at: its address, unless that is a place on the same page, which such a link
    /// only names.
    pub fn bare(&self) -> String {
        let here = self.place.starts_with('#');
        if here { String::new() } else { Film::new(&self.place).link().text().to_owned() }
    }
}

/// One side: the text it is, and where in the words it goes.
#[derive(Debug)]
pub struct Side {
    pub at: usize,
    pub text: String,
}

/// What stands right before and after a piece of a text; `None` for the start or end of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Near(pub Option<char>, pub Option<char>);

impl Near {
    /// A sign for a mark, which another mark may not touch.
    const MARK: char = '*';

    /// The sign a text begins with, where a tag that opens a mark counts as one: two marks side by side would be read as another.
    pub fn next(text: &str) -> Option<char> {
        let first = text.chars().next()?;
        Some(if first == '<' && Self::marks(text, false) { Self::MARK } else { first })
    }

    /// The one it ends with, where a tag that closes a mark does.
    pub fn last(text: &str) -> Option<char> {
        let last = text.chars().next_back()?;
        let tag = || text.get(text.rfind('<')?..);
        Some(if last == '>' && tag().is_some_and(|tag| Self::marks(tag, true)) { Self::MARK } else { last })
    }

    /// Whether a text begins with a tag that is a mark, and is the end of words or not.
    fn marks(text: &str, ends: bool) -> bool {
        let name = match tokens(text).next() {
            Some(Token::StartTag(tag)) if !ends => tag.name,
            Some(Token::EndTag(tag)) if ends => tag.name,
            _ => return false,
        };
        matches!(Part::of(&name, &Given::new()), Part::Around(Around::Mark(..)))
    }

    /// Whether markdown takes a mark between these two for the side of the words that `inner` is in.
    fn opens(outer: Option<char>, inner: Option<char>) -> bool {
        let letter = |sign: Option<char>| sign.is_some_and(char::is_alphanumeric);
        outer != Some(Self::MARK) && (letter(inner) || !letter(outer))
    }
}

impl Around {
    /// Both sides for these words, with the blanks at their ends outside; none when there is nothing between.
    pub fn sides(&self, words: &str, near: Near) -> (Side, Side) {
        let mut kept = words.trim();
        let start = words.find(kept).unwrap_or_default();
        if words.get(start + kept.len()..).is_some_and(|after| after.starts_with('\n')) {
            // The backslash that breaks a line belongs to the end of it.
            kept = kept.strip_suffix('\\').unwrap_or(kept);
        }
        let end = start + kept.len();
        let tags = |name: &str| (format!("<{name}>"), format!("</{name}>"));
        let (open, close) = match self {
            _ if kept.is_empty() => (String::new(), String::new()),
            Self::Mark(mark, tag) => {
                let near = Near(near.0.filter(|_| start == 0), near.1.filter(|_| end == words.len()));
                let marked = Near::opens(near.0, kept.chars().next()) && Near::opens(near.1, kept.chars().next_back());
                if marked { ((*mark).to_owned(), (*mark).to_owned()) } else { tags(tag) }
            }
            Self::Tag(tag) => tags(tag),
            Self::Link(To { place, title }) => ("[".to_owned(), format!("]({})", Target { place, title })),
            Self::Quote => ("\u{201c}".to_owned(), "\u{201d}".to_owned()),
            Self::Code => {
                let fence = fence(kept, 1);
                let gap = if kept.starts_with('`') || kept.ends_with('`') { " " } else { "" };
                (format!("{fence}{gap}"), format!("{gap}{fence}"))
            }
            Self::Whole => (String::new(), String::new()),
        };
        // What was cut off stays where it is.
        let lead = words.get(..start).unwrap_or_default();
        let tail = words.get(end..).unwrap_or_default();
        (Side { at: start, text: format!("{lead}{open}") }, Side { at: end, text: format!("{close}{tail}") })
    }

    /// The words with both sides.
    pub fn wrap(&self, words: &str, near: Near) -> String {
        let (open, close) = self.sides(words, near);
        format!("{}{}{}", open.text, words.get(open.at..close.at).unwrap_or_default(), close.text)
    }
}
