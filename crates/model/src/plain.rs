use std::collections::{BTreeMap, BTreeSet};
use std::iter;
use std::sync::LazyLock;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::{Collator, CollatorPreferences};
use icu_properties::props::{CanonicalCombiningClass, DefaultIgnorableCodePoint, JoiningType, Script};
use icu_properties::{CodePointMapData, CodePointMapDataBorrowed, CodePointSetData, CodePointSetDataBorrowed};
use unicode_normalization::char::{canonical_combining_class, decompose_canonical, decompose_compatible};
use unicode_normalization::{IsNormalized, UnicodeNormalization as _, is_nfkc_quick};

/// A text made plain, so that one typed in haste finds one written with care: compatible forms are one (NFKC), large
/// letters are small, and letters that Unicode's order of letters (its root collation) has as one at the first level are
/// one: `é` is `e`, `ł` is `l` and `æ` is `ae`, but `й` is not `и`. Digits of every script are `0` to `9`, points that are
/// mostly left out go, as those of Hebrew and Arabic, and so does what only says where a word may break or stretch.
pub struct Plain;

/// The scripts whose marks go: those with points, by the classes Unicode has for these alone, and what is of every script.
/// In the others a mark is a tone or a vowel, and without it a word is another.
static POINTED: LazyLock<BTreeSet<Script>> = LazyLock::new(|| {
    let classes = CodePointMapData::<CanonicalCombiningClass>::new();
    let points = classes.iter_ranges().filter(|some| {
        let first = char::from_u32(*some.range.start());
        first.is_some_and(|first| Plain::POINTS.contains(&canonical_combining_class(first)))
    });
    let scripts = CodePointMapData::<Script>::new();
    points.flat_map(|some| some.range).map(|letter| scripts.get32(letter)).collect()
});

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
    let digits = ('0'..='9').map(String::from);
    let pairs = latin().flat_map(|one| latin().map(move |two| one.clone() + &two));
    let names: BTreeMap<Vec<u8>, String> = latin().chain(pairs).chain(digits).map(|name| (key(&name), name)).collect();
    let named = |letter: char| {
        let written = String::from(letter);
        let mut bare = String::new();
        decompose_canonical(letter, |part| bare.extend((!Plain::mark(part)).then_some(part)));
        let whole = key(&written);
        // A letter of its own keeps its mark.
        if whole == key(&bare) { names.get(&whole).cloned() } else { Some(written) }
    };
    let letters = ('\u{80}'..=char::MAX).filter(|letter| letter.is_lowercase() || letter.is_numeric());
    letters.filter_map(|letter| Some((letter, named(letter)?))).collect()
});

impl Plain {
    /// The combining classes of points: "fixed position" ones, which Hebrew, Arabic and Syriac have.
    const POINTS: std::ops::RangeInclusive<u8> = 10..=36;
    /// That of marks that go across a letter.
    const ACROSS: u8 = 1;
    /// The first class of those that go over or under one, or beside it.
    const AROUND: u8 = 200;
    /// The most that joins one letter, as Unicode has it for a text that is read as it comes (UAX 15, "stream-safe").
    const JOINED: usize = 30;

    /// Whether this is a mark a word is read without.
    fn mark(letter: char) -> bool {
        const SCRIPTS: CodePointMapDataBorrowed<'static, Script> = CodePointMapData::new();
        let class = canonical_combining_class(letter);
        let there = class == Self::ACROSS || Self::POINTS.contains(&class) || class >= Self::AROUND;
        there && POINTED.contains(&SCRIPTS.get(letter))
    }

    /// Whether this says nothing itself: it is not shown, as a soft hyphen, or it only stretches the word it is in.
    fn silent(letter: char) -> bool {
        const UNSEEN: CodePointSetDataBorrowed<'static> = CodePointSetData::new::<DefaultIgnorableCodePoint>();
        const JOINS: CodePointMapDataBorrowed<'static, JoiningType> = CodePointMapData::new();
        !letter.is_ascii() && (UNSEEN.contains(letter) || JOINS.get(letter) == JoiningType::JoinCausing)
    }

    /// The text made plain. That of two texts in a row is that of the one and the other wherever a [part](Self::parts)
    /// ends, so each line of it is made of the same line of the text.
    #[must_use]
    pub fn of(text: &str) -> String {
        Self::made(text, |part, plain| {
            let mut bare = String::with_capacity(part.len());
            for letter in Self::small(part) {
                match LETTERS.get(&letter) {
                    Some(name) => bare.push_str(name),
                    None => bare.extend(iter::once(letter).nfkd().filter(|part| !Self::mark(*part))),
                }
            }
            plain.extend(bare.nfc());
        })
    }

    /// The text with small letters for large ones, all that is silent gone and all else as it is, to tell a letter with a mark
    /// from one without.
    #[must_use]
    pub fn cased(text: &str) -> String {
        Self::made(text, |part, plain| plain.extend(Self::small(part)))
    }

    /// By way of the large letter, or the two small sigmas stay two, and `ß` is not `ss`.
    fn small(part: &str) -> impl Iterator<Item = char> {
        let heard = part.chars().filter(|letter| !Self::silent(*letter)).nfkc().filter(|letter| !Self::silent(*letter));
        heard.flat_map(char::to_uppercase).flat_map(char::to_lowercase).nfc()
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
            let mut next = rest.char_indices().skip(1).enumerate();
            let next = next.find(|(joined, (_, letter))| *joined == Self::JOINED || Self::starts(*letter));
            let (part, after) = rest.split_at_checked(next.map_or(rest.len(), |(_, (at, _))| at))?;
            rest = after;
            (!part.is_empty()).then_some(part)
        })
    }

    /// The same text in pieces of `most` bytes and the rest of a part.
    pub fn pieces(text: &str, most: usize) -> impl Iterator<Item = &str> {
        let mut rest = text;
        iter::from_fn(move || {
            let near = rest.ceil_char_boundary(most);
            let joined = Self::parts(rest.get(near..)?).next().map_or(0, str::len);
            let (piece, after) = rest.split_at_checked(near + joined)?;
            rest = after;
            (!piece.is_empty()).then_some(piece)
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
        !Self::silent(first)
            && canonical_combining_class(first) == 0
            && is_nfkc_quick(iter::once(first)) != IsNormalized::Maybe
    }
}

#[cfg(test)]
mod tests;
