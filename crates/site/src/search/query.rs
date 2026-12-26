use std::ops::Range;

use memchr::memmem::Finder;
use model::{Plain, Worded};
use unicode_normalization::char::is_combining_mark;
use unicode_segmentation::UnicodeSegmentation as _;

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
    fn at(text: &str, place: &Range<usize>) -> Self {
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

/// One word that is looked for.
#[derive(Debug)]
struct Word {
    text: String,
    finder: Finder<'static>,
}

impl Word {
    /// Every place a plain text has it, and how.
    fn places<'t>(&'t self, plain: &'t str) -> impl Iterator<Item = (Range<usize>, Level)> + 't {
        self.finder.find_iter(plain.as_bytes()).map(move |start| {
            let place = start..start + self.text.len();
            let level = Level::at(plain, &place);
            (place, level)
        })
    }

    /// The best way a plain text has it.
    fn level(&self, plain: &str) -> Option<Level> {
        let mut best = None;
        for (_, level) in self.places(plain) {
            if level == Level::Whole {
                return Some(level);
            }
            best = Some(best.map_or(level, |best| level.min(best)));
        }
        best
    }
}

/// What a reader looks for: words, all of which a page must have. A word is a run of letters and digits, and any other sign
/// stands between two.
#[derive(Debug)]
pub struct Query {
    typed: String,
    /// The longest first: it is in the fewest pages, and what lacks one word is not asked for the others.
    words: Vec<Word>,
}

impl Query {
    /// The most letters of what is typed that are looked for. A search takes as long as it has words.
    pub const LETTERS: usize = 100;

    /// The search for what is typed.
    #[must_use]
    pub fn of(typed: &str) -> Self {
        let typed: String = typed.trim().chars().take(Self::LETTERS).collect();
        let plain = Plain::of(&typed);
        let between = |letter: char| !letter.is_alphanumeric() && !is_combining_mark(letter);
        let mut texts: Vec<&str> = plain.split(between).filter(|word| !word.is_empty()).collect();
        texts.sort_by_key(|word| (std::cmp::Reverse(word.len()), *word));
        texts.dedup();
        let word = |text: &str| Word { text: text.to_owned(), finder: Finder::new(text).into_owned() };
        Self { words: texts.into_iter().map(word).collect(), typed }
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

    /// How a page has the words, as good as its worst one, and whether one of them is so only below its
    /// [head](Worded::head); `None` when it lacks one, or when there are none.
    pub(super) fn rank(&self, plain: &str) -> Option<(Level, bool)> {
        let mut worst = None;
        for word in &self.words {
            worst = worst.max(Some(word.level(plain)?));
        }
        let level = worst?;
        let head = plain.match_indices('\n').nth(Worded::HEAD - 1).and_then(|(end, _)| plain.get(..end));
        let head = head.unwrap_or(plain);
        Some((level, !self.words.iter().all(|word| word.level(head).is_some_and(|there| there <= level))))
    }

    /// How many words there are.
    pub(super) fn count(&self) -> usize {
        self.words.len()
    }

    /// How many of the words a plain text has at least as well as `level`.
    pub(super) fn words(&self, plain: &str, level: Level) -> usize {
        self.words.iter().filter(|word| word.level(plain).is_some_and(|there| there <= level)).count()
    }

    /// The first place a plain text has one of the words at least as well as `level`, and the longest there.
    pub(super) fn first(&self, plain: &str, level: Level) -> Option<Range<usize>> {
        let first = |word: &Word| word.places(plain).find(|(_, there)| *there <= level).map(|(place, _)| place);
        self.words.iter().filter_map(first).min_by_key(|place| (place.start, std::cmp::Reverse(place.end)))
    }

    /// Every such place.
    pub(super) fn places(&self, plain: &str, level: Level) -> Vec<Range<usize>> {
        let places = self.words.iter().flat_map(|word| word.places(plain));
        places.filter(|(_, there)| *there <= level).map(|(place, _)| place).collect()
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
