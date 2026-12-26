use std::collections::BTreeMap;
use std::iter;
use std::sync::LazyLock;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::{Collator, CollatorPreferences};
use unicode_normalization::char::{canonical_combining_class, decompose_canonical, decompose_compatible};
use unicode_normalization::{IsNormalized, UnicodeNormalization as _, is_nfkc_quick};

/// A text made plain, so that one typed in haste finds one written with care: compatible forms are one (NFKC), large
/// letters are small, and letters that Unicode's order of letters (its root collation) has as one at the first level are
/// one: `é` is `e`, `ł` is `l` and `æ` is `ae`, but `й` is not `и`.
pub struct Plain;

/// The small letters that marks alone do not explain, and what is written for each.
static LETTERS: LazyLock<BTreeMap<char, String>> = LazyLock::new(|| {
    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Primary);
    // Its data is part of the program. Without it a letter would only lose its marks.
    let Ok(order) = Collator::try_new(CollatorPreferences::default(), options) else {
        return BTreeMap::new();
    };
    let key = |text: &str| {
        let mut key = Vec::new();
        let Ok(()) = order.write_sort_key_to(text, &mut key);
        key
    };
    let latin = || ('a'..='z').map(String::from);
    let pairs = latin().flat_map(|one| latin().map(move |two| one.clone() + &two));
    let names: BTreeMap<Vec<u8>, String> = latin().chain(pairs).map(|name| (key(&name), name)).collect();
    let named = |letter: char| {
        let written = String::from(letter);
        let mut bare = String::new();
        decompose_canonical(letter, |part| bare.extend((!Plain::MARKS.contains(&part)).then_some(part)));
        if bare == written {
            return names.get(&key(&written)).cloned();
        }
        // A letter of its own keeps its mark.
        (key(&written) != key(&bare)).then_some(written)
    };
    let letters = ('\u{80}'..=char::MAX).filter(|letter| letter.is_lowercase());
    letters.filter_map(|letter| Some((letter, named(letter)?))).collect()
});

impl Plain {
    /// The Unicode block of the marks that go over and under letters, "Combining Diacritical Marks".
    const MARKS: std::ops::RangeInclusive<char> = '\u{300}'..='\u{36f}';

    /// The text made plain. That of two texts in a row is that of the one and the other wherever a [part](Self::parts)
    /// ends, so each line of it is made of the same line of the text.
    #[must_use]
    pub fn of(text: &str) -> String {
        Self::made(text, |part, plain| {
            let mut bare = String::with_capacity(part.len());
            for letter in Self::small(part) {
                match LETTERS.get(&letter) {
                    Some(name) => bare.push_str(name),
                    None => bare.extend(iter::once(letter).nfkd().filter(|part| !Self::MARKS.contains(part))),
                }
            }
            plain.extend(bare.nfc());
        })
    }

    /// The text with small letters for large ones and all else as it is, to tell a letter with a mark from one without.
    #[must_use]
    pub fn cased(text: &str) -> String {
        Self::made(text, |part, plain| plain.extend(Self::small(part)))
    }

    /// By way of the large letter, or the two small sigmas stay two, and `ß` is not `ss`.
    fn small(part: &str) -> impl Iterator<Item = char> {
        part.nfkc().flat_map(char::to_uppercase).flat_map(char::to_lowercase).nfc()
    }

    fn made(text: &str, fold: impl Fn(&str, &mut String)) -> String {
        let mut made = String::with_capacity(text.len());
        let mut rest = text;
        while !rest.is_empty() {
            let ascii = rest.bytes().take_while(u8::is_ascii).count();
            // The last of them may have a mark that is written after it.
            let marked = rest.get(ascii..).and_then(|rest| rest.chars().next()).is_some_and(|next| !Self::starts(next));
            let ascii = ascii.saturating_sub(usize::from(marked));
            let (run, after) = rest.split_at_checked(ascii).unwrap_or_default();
            made.extend(run.chars().map(|letter| letter.to_ascii_lowercase()));
            let Some(part) = Self::parts(after).next() else { break };
            fold(part, &mut made);
            rest = after.strip_prefix(part).unwrap_or_default();
        }
        made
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
            ("Łódź", "lodz"),
            ("Søren", "soren"),
            ("Æble", "aeble"),
            ("œuvre", "oeuvre"),
            ("Đak", "dak"),
            ("ёлка", "елка"),
            ("Їжак", "іжак"),
        ] {
            assert_eq!(Plain::of(written), Plain::of(typed), "{written} and {typed}");
        }
        for (one, other) in [("か", "が"), ("мой", "мои"), ("han", "þan")] {
            assert_ne!(Plain::of(one), Plain::of(other), "a letter of its own");
        }
        assert_eq!(Plain::of("и\u{306}"), Plain::of("Й"));
        assert_eq!(Plain::cased("FÅR Straße a\u{30a}"), "får strasse å");
        assert_eq!(Plain::of("a\nb\u{301}\n\u{c}\nc"), "a\nb\n\u{c}\nc", "line for line");
    }

    proptest! {
        #[test]
        fn a_text_made_plain_is_that_of_its_parts(text in "\\PC{0,24}|[a-zß-ӿ\u{300}-\u{36f}가-힣ｦ-ﾟ\n ]{0,24}") {
            let plain = Plain::of(&text);
            let parts: String = Plain::parts(&text).map(Plain::of).collect();
            prop_assert_eq!(&parts, &plain);
            prop_assert_eq!(Plain::of(&plain), plain.clone(), "what is plain stays so");
            prop_assert_eq!(Plain::parts(&text).collect::<String>(), text.clone());
            prop_assert_eq!(plain.split('\n').count(), text.split('\n').count());
        }
    }
}
