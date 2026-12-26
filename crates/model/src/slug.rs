use std::fmt;
use std::str::FromStr;

use unicode_normalization::char::is_combining_mark;

use crate::compose::composed;

/// One part of a route, made from a file or folder name: `gear-ratios`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

/// Why a name makes no slug.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SlugError {
    /// Nothing is left once spaces and punctuation are gone.
    #[error("the name has no letters or digits")]
    Empty,
}

impl FromStr for Slug {
    type Err = SlugError;

    /// Lowercases, turns spaces and underscores into dashes, keeps letters, digits and dashes.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::keeping(name, |_| false)
    }
}

impl Slug {
    /// The slug of a tag, which keeps its signs, so that `c`, `c++` and `c#` are three: all of ASCII that a part of an
    /// address may hold, as it is or percent-encoded.
    ///
    /// # Errors
    /// When there is no letter or digit, which leaves `.` and `..` out too.
    pub fn tag(word: &str) -> Result<Self, SlugError> {
        let tag = Self::keeping(word, |c| c.is_ascii_punctuation() && !matches!(c, '/' | '\\'))?;
        if tag.0.contains(char::is_alphanumeric) { Ok(tag) } else { Err(SlugError::Empty) }
    }

    fn keeping(name: &str, sign: impl Fn(char) -> bool) -> Result<Self, SlugError> {
        let mut slug = String::with_capacity(name.len());
        let mut letter = false;
        for c in composed(name).chars().flat_map(char::to_lowercase) {
            letter = c.is_alphanumeric() || letter && Self::marks(c);
            if letter {
                slug.push(c);
            } else if c == '-' || c == '_' || c.is_whitespace() {
                if !slug.ends_with('-') {
                    slug.push('-');
                }
            } else if sign(c) {
                slug.push(c);
            }
        }
        let slug = slug.trim_matches('-');
        if slug.is_empty() { Err(SlugError::Empty) } else { Ok(Self(composed(slug).into_owned())) }
    }
}

impl Slug {
    /// Whether it belongs to the letter before it, as the vowels and tones of many scripts do. Those that make an
    /// emoji of a digit do not.
    #[must_use]
    pub fn marks(c: char) -> bool {
        is_combining_mark(c) && !matches!(c, '\u{20d0}'..='\u{20ff}' | '\u{fe00}'..='\u{fe0f}')
    }

    /// The slug of each part of a path, outermost first.
    ///
    /// # Errors
    /// When a part has no letters or digits.
    pub fn all(path: &crate::Path) -> Result<Vec<Self>, SlugError> {
        path.parts().map(str::parse).collect()
    }

    /// The same, with a day before it: `2026-12-18-gear-ratios`.
    #[must_use]
    pub fn dated(&self, day: jiff::civil::Date) -> Self {
        Self(format!("{day}-{self}"))
    }

    /// The slug as words: `gear ratios`.
    #[must_use]
    pub fn words(&self) -> String {
        self.0.replace('-', " ")
    }

    /// The slug as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Slug, SlugError};

    #[test]
    fn names_become_lowercase_dashed_slugs() {
        assert_eq!("Gear Ratios_2".parse::<Slug>().unwrap().as_str(), "gear-ratios-2");
        assert_eq!("  été!  ".parse::<Slug>().unwrap().as_str(), "été");
        assert_eq!("E\u{301}te\u{301}".parse::<Slug>().unwrap().as_str(), "été", "accents compose");
        let day = jiff::civil::date(2026, 12, 18);
        assert_eq!("Gears".parse::<Slug>().unwrap().dated(day).as_str(), "2026-12-18-gears");
        assert_eq!("a -- b".parse::<Slug>().unwrap().as_str(), "a-b");
    }

    #[test]
    fn a_letter_keeps_its_marks_in_every_script() {
        for name in ["ข่าว", "क्या", "শুভ", "שָׁלוֹם", "العَرَبِيَّة"] {
            assert_eq!(name.parse::<Slug>().unwrap().as_str(), name.to_lowercase());
        }
        assert_eq!("1\u{fe0f}\u{20e3} go".parse::<Slug>().unwrap().as_str(), "1-go", "a digit in a box");
        assert_eq!("\u{e48}".parse::<Slug>(), Err(SlugError::Empty), "a mark on nothing");
    }

    #[test]
    fn a_tag_keeps_the_signs_that_tell_it_apart() {
        for (word, slug) in
            [("C++", "c++"), ("c#", "c#"), (".NET", ".net"), ("Bread Baking", "bread-baking"), ("a/b", "ab")]
        {
            assert_eq!(Slug::tag(word).unwrap().as_str(), slug, "{word}");
        }
        for word in ["..", ".", "++", "🚲", "/"] {
            assert_eq!(Slug::tag(word), Err(SlugError::Empty), "{word}");
        }
    }

    #[test]
    fn punctuation_alone_makes_no_slug() {
        assert_eq!("!!".parse::<Slug>(), Err(SlugError::Empty));
    }
}
