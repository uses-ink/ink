use std::ops::Range;

use model::Plain;
use unicode_normalization::char::is_combining_mark;
use unicode_segmentation::UnicodeSegmentation as _;

use super::words::Words;

/// How a word is found in a text, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// As a word.
    Whole,
    /// At the start of one.
    Begins,
    /// Inside one.
    Inside,
}

impl Level {
    /// That of what is at this place of a text.
    pub(super) fn at(text: &str, place: &Range<usize>) -> Self {
        if !Self::edge(text, place.start) {
            Self::Inside
        } else if Self::edge(text, place.end) {
            Self::Whole
        } else {
            Self::Begins
        }
    }

    /// Whether a word may start or end here: Unicode's rules for words (UAX 29) part the two letters around it. In a script
    /// written without spaces they part all letters.
    fn edge(text: &str, at: usize) -> bool {
        // A single letter is in millions of places. For what ASCII has beside a word the rules come to this.
        let near = text.as_bytes().get(at.saturating_sub(1)..=at);
        if let Some([before, after]) = near.filter(|near| near.is_ascii()) {
            let joins = |letter: &u8| letter.is_ascii_alphanumeric() || *letter == b'_';
            return !(joins(before) && joins(after));
        }
        Self::parted(text, at)
    }

    fn parted(text: &str, at: usize) -> bool {
        let around = text.split_at_checked(at).and_then(|(before, after)| {
            let start = before.char_indices().next_back()?.0;
            text.get(start..at + after.chars().next()?.len_utf8())
        });
        around.is_none_or(|pair| pair.split_word_bounds().nth(1).is_some())
    }
}

/// What a reader looks for: words, all of which a page must have. A word is a run of letters and digits, and any other sign
/// stands between two.
#[derive(Debug)]
pub struct Query {
    typed: String,
    /// The words made plain.
    pub(super) plain: Option<Words>,
    /// The same with the marks they were typed with, when they have some: pages that say it so go first.
    pub(super) marked: Option<Words>,
}

impl Query {
    /// The most letters of what is typed that are looked for.
    pub const LETTERS: usize = 100;

    /// The search for what is typed.
    #[must_use]
    pub fn of(typed: &str) -> Self {
        let typed: String = typed.trim().chars().take(Self::LETTERS).collect();
        let (plain, cased) = (Plain::of(&typed), Plain::cased(&typed));
        let within = |letter: char| letter.is_alphanumeric() || is_combining_mark(letter);
        let marked = Words::of(&cased, within).filter(|_| cased != plain);
        Self { plain: Words::of(&plain, within), marked, typed }
    }

    /// The search an address asks for after its `?`, as a form sends it.
    #[must_use]
    pub fn asked(query: Option<&str>) -> Self {
        let mut pairs = url::form_urlencoded::parse(query.unwrap_or_default().as_bytes());
        Self::of(&pairs.find(|(key, _)| key == Self::KEY).map(|(_, typed)| typed).unwrap_or_default())
    }

    /// What the field is called in an address.
    pub const KEY: &str = "q";

    /// What was typed, as far as it is looked for.
    #[must_use]
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// Whether nothing was typed.
    #[must_use]
    pub fn blank(&self) -> bool {
        self.typed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Level;

    #[test]
    fn beside_a_word_ascii_is_parted_as_unicode_has_it() {
        let ascii = || (0..128_u8).map(char::from);
        for (before, after) in ascii().flat_map(|before| ascii().map(move |after| (before, after))) {
            if before.is_alphanumeric() || after.is_alphanumeric() {
                let pair = format!("{before}{after}");
                assert_eq!(Level::edge(&pair, 1), Level::parted(&pair, 1), "{pair:?}");
            }
        }
        assert!(Level::edge("a", 0) && Level::edge("a", 1));
    }
}
