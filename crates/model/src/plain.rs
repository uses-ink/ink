use std::iter;

use unicode_normalization::char::{canonical_combining_class, decompose_compatible};
use unicode_normalization::{IsNormalized, UnicodeNormalization as _, is_nfkc_quick};

/// A text made plain, so that one typed in haste finds one written with care: compatible forms are one (NFKC), marks
/// over and under letters are gone, and so is what tells large letters from small ones, all as Unicode has it.
pub struct Plain;

impl Plain {
    /// The Unicode block of the marks that go over and under letters, "Combining Diacritical Marks".
    const MARKS: std::ops::RangeInclusive<char> = '\u{300}'..='\u{36f}';

    /// The text made plain. That of two texts in a row is that of the one and the other wherever a [part](Self::parts)
    /// ends, so each line of it is made of the same line of the text.
    #[must_use]
    pub fn of(text: &str) -> String {
        let mut plain = String::with_capacity(text.len());
        let mut rest = text;
        while !rest.is_empty() {
            let ascii = rest.bytes().take_while(u8::is_ascii).count();
            let (run, after) = rest.split_at_checked(ascii).unwrap_or_default();
            plain.extend(run.chars().map(|letter| letter.to_ascii_lowercase()));
            let Some(part) = Self::parts(after).next() else { break };
            plain.extend(Self::fold(part));
            rest = after.strip_prefix(part).unwrap_or_default();
        }
        plain
    }

    /// The parts of a text that are made plain each by itself: a letter with all that joins it.
    pub fn parts(text: &str) -> impl Iterator<Item = &str> {
        let mut rest = text;
        iter::from_fn(move || {
            let next = rest.char_indices().skip(1).find(|(_, letter)| Self::starts(*letter));
            let (part, after) = rest.split_at_checked(next.map_or(rest.len(), |(at, _)| at))?;
            rest = after;
            (!part.is_empty()).then_some(part)
        })
    }

    fn fold(part: &str) -> impl Iterator<Item = char> {
        let bare = part.nfkd().filter(|letter| !Self::MARKS.contains(letter));
        // By way of the large letter, or the two small sigmas stay two, and `ß` is not `ss`.
        let folded = bare.flat_map(char::to_uppercase).flat_map(char::to_lowercase);
        folded.nfkd().filter(|letter| !Self::MARKS.contains(letter)).nfc()
    }

    /// Whether nothing before a letter changes it, nor it what is before.
    fn starts(letter: char) -> bool {
        if letter.is_ascii() {
            return true;
        }
        let mut first = None;
        decompose_compatible(letter, |part| {
            first.get_or_insert(part);
        });
        let first = first.unwrap_or(letter);
        canonical_combining_class(first) == 0 && is_nfkc_quick(iter::once(first)) != IsNormalized::Maybe
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Plain;

    #[test]
    fn what_is_typed_in_haste_is_what_was_written_with_care() {
        for (written, typed) in [
            ("Café", "cafe"),
            ("Cafe\u{301}", "cafe"),
            ("Straße", "STRASSE"),
            ("ışık", "IŞIK"),
            ("ışık", "isik"),
            ("İstanbul", "istanbul"),
            ("ΟΔΟΣ", "οδος"),
            ("ＡＢＣ", "abc"),
            ("ﬁn", "fin"),
            ("ｶﾞ", "ガ"),
            ("\u{1112}\u{1161}\u{11ab}", "한"),
        ] {
            assert_eq!(Plain::of(written), Plain::of(typed), "{written} and {typed}");
        }
        assert_ne!(Plain::of("か"), Plain::of("が"), "a letter of its own");
        assert_eq!(Plain::of("a\nb\u{301}\n\u{c}\nc"), "a\nb\n\u{c}\nc", "line for line");
    }

    proptest! {
        #[test]
        fn a_text_made_plain_is_that_of_its_parts(text in "\\PC{0,24}|[a-zß-ӿ\u{300}-\u{36f}가-힣ｦ-ﾟ\n ]{0,24}") {
            let plain = Plain::of(&text);
            let parts: String = Plain::parts(&text).map(Plain::of).collect();
            prop_assert_eq!(&parts, &plain);
            prop_assert_eq!(Plain::parts(&text).collect::<String>(), text.clone());
            prop_assert_eq!(plain.split('\n').count(), text.split('\n').count());
        }
    }
}
