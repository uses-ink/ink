use std::fmt;

use strum::VariantArray as _;

use crate::math::Notation;
use crate::{Key, Look, Near};

/// What a parser or decoder says went wrong, on one line, for a note.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Reason(String);

impl Reason {
    /// The words of `says`, its line breaks and indentation made single spaces.
    pub fn of(says: impl fmt::Display) -> Self {
        Self(says.to_string().split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A value a writer gave that is not of the kind its key takes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Misfit {
    /// The key.
    pub key: Key,
    /// The value as written.
    pub text: String,
    /// What the key takes.
    pub wanted: String,
}

impl Misfit {
    /// The longest value that is told as it is, in letters: enough for any slip in a word or a date.
    const TOLD: usize = 60;

    /// The value that was probably meant, where the key takes one of a few words.
    #[must_use]
    pub fn meant(&self) -> Near {
        match self.key {
            Key::Look => Near::of(&self.text, Look::VARIANTS),
            Key::Math => Near::of(&self.text, Notation::VARIANTS),
            _ => Near::default(),
        }
    }
}

impl fmt::Display for Misfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.text.chars().count() {
            0 => write!(f, "{} cannot be empty", self.key),
            1..=Self::TOLD => write!(f, "{} cannot be {}", self.key, self.text),
            letters => write!(f, "{} cannot be a text of {letters} letters", self.key),
        }?;
        // A draft is never published for a slip in the word that keeps it back.
        match self.key {
            Key::Draft => f.write_str(", so the file is left out, in case it is one"),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Misfit, Reason};
    use crate::Key;

    #[test]
    fn a_long_value_is_told_by_its_length() {
        let misfit = Misfit { key: Key::Look, text: "é".repeat(61), wanted: "quiet".to_owned() };
        assert_eq!(misfit.to_string(), "look cannot be a text of 61 letters");
    }

    #[test]
    fn nothing_is_told_as_nothing() {
        let misfit = Misfit { key: Key::Look, text: String::new(), wanted: "quiet".to_owned() };
        assert_eq!(misfit.to_string(), "look cannot be empty");
    }

    #[test]
    fn a_reason_is_always_one_line() {
        let reason = Reason::of("error: bad\n --> <input>:1:8\n  |");
        assert_eq!(reason.to_string(), "error: bad --> <input>:1:8 |");
    }
}
