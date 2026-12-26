/// What a writer probably meant by a name ink does not know, if any
/// name comes close.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Near(Option<String>);

impl Near {
    /// The longest name worth comparing, in bytes: longer than any a person mistypes.
    const LONGEST: usize = 128;

    /// The farthest one slip of the keyboard is, with or without a letter more or less.
    pub const SLIP: usize = 3;

    /// How far `typed` is from `name`, whatever their case: two for each slip of the keyboard, one more when a
    /// letter was lost or added, since swapping or missing a key is likelier. `None` when one cannot be meant by
    /// the other: more than a slip for three letters.
    #[must_use]
    pub fn far(typed: &str, name: &str) -> Option<usize> {
        let most = typed.len().max(name.len()) / 3;
        if typed.len().abs_diff(name.len()) > most || typed.len().max(name.len()) > Self::LONGEST {
            return None;
        }
        let slips = strsim::osa_distance(&typed.to_lowercase(), &name.to_lowercase());
        (slips <= most).then_some(2 * slips + usize::from(typed.len() != name.len()))
    }

    /// The nearest of these names, of equals the first in the alphabet.
    #[must_use]
    pub fn nearest(names: impl IntoIterator<Item = (usize, String)>) -> Self {
        Self(names.into_iter().min().map(|(_, name)| name))
    }

    /// The one of these names closest to `typed`.
    #[must_use]
    pub fn of<T: ToString>(typed: &str, names: impl IntoIterator<Item = T>) -> Self {
        let names = names.into_iter().map(|name| name.to_string());
        Self::nearest(names.filter_map(|name| Some((Self::far(typed, &name)?, name))))
    }

    /// The name, when there is one.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.0.as_deref()
    }

    /// The question it makes, when there is a name.
    #[must_use]
    pub fn question(&self) -> Option<String> {
        self.name().map(|name| format!("did you mean {name}?"))
    }
}

#[cfg(test)]
mod tests {
    use super::Near;

    #[test]
    fn a_slip_is_forgiven_and_another_word_is_not() {
        let keys = ["title", "date", "draft", "look"];
        for (typed, meant) in [("titel", "title"), ("Title", "title"), ("dates", "date"), ("drfat", "draft")] {
            assert_eq!(Near::of(typed, keys).name(), Some(meant), "{typed}");
        }
        for typed in ["category", "x", "", "weight", &"title".repeat(99)] {
            assert_eq!(Near::of(typed, keys), Near::default(), "{typed}");
        }
        assert_eq!(Near::of("rsut", ["rst", "rust"]).name(), Some("rust"), "two keys swapped, not one lost");
        assert_eq!(Near::of("titel", keys).question().as_deref(), Some("did you mean title?"));
        assert_eq!(Near::default().question(), None);
        assert_eq!(Near::of("abcdef", ["abcxyf", "abdcef"]).name(), Some("abdcef"), "one slip is nearer than two");
        let long = "a".repeat(128);
        assert_eq!(Near::far(&format!("{}b", &long[1..]), &long), Some(2), "the longest a person types");
        assert_eq!(Near::far(&format!("{long}a"), &long), None);
    }
}
