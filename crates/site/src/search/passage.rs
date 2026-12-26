use std::ops::Range;

use model::{Plain, Worded, Wording};
use unicode_segmentation::UnicodeSegmentation as _;

use super::words::Words;
use super::{Level, Stint};

/// Where in a page the words of a search are: a part of one line of it, as it was typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    /// It in order, and whether each part is a word that was looked for.
    pub parts: Vec<(bool, String)>,
    /// Whether the line goes on before it, and after.
    pub cut: (bool, bool),
    /// Which line of the text it is from, the first being 1.
    pub line: usize,
    /// Whether the page shows it as text, so that a browser can open the page there.
    pub shown: bool,
}

impl Passage {
    /// The most letters beside the first word that was found, on each side: with them it is two lines of a page.
    const AROUND: usize = 80;

    /// The passage of a page with the most of the words; `None` when its text has none of them, or the time ends before
    /// that is known. Of a text as long as a writer likes it keeps no more than this.
    pub(super) fn of(words: &Words, level: Level, plain: &str, typed: &str, stint: &Stint<'_>) -> Option<Self> {
        let mut shown = true;
        let mut best = None;
        for (number, line) in plain.split('\n').enumerate().skip(Worded::HEAD) {
            if line == Wording::PICTURES {
                shown = false;
                continue;
            }
            // What the page shows goes first, then the line with the most of them, then the first.
            let had = best.map_or(0, |(_, had, _)| had);
            if had == words.count() || (had > 0 && !shown) {
                break;
            }
            let here = words.on(line, level, stint);
            if here > had {
                best = Some((number, here, shown));
            }
        }
        let (number, _, shown) = best?;
        let (plain, typed) = (plain.split('\n').nth(number)?, typed.split('\n').nth(number)?);
        let first = words.first(plain, level, stint)?;
        let first = Self::typed(Self::ends(typed, stint), &first);
        if stint.over() {
            return None;
        }
        let part = Self::around(typed, &first);
        let cut = (part.start > 0, part.end < typed.len());
        let typed = typed.get(part)?;
        let ends: Vec<_> = Self::ends(typed, stint).collect();
        let places = words.at(&Plain::of(typed), level, stint);
        let places = places.iter().map(|place| Self::typed(ends.iter().copied(), place));
        Some(Self { parts: Self::parts(typed, places), cut, line: number + 1 - Worded::HEAD, shown })
    }

    /// Where each part of a line ends that is made plain by itself: made plain, and as it was typed. As far as there is time.
    fn ends(line: &str, stint: &Stint<'_>) -> impl Iterator<Item = (usize, usize)> {
        let ends = Plain::parts(line).scan((0, 0), |(plain, typed), part| {
            let made = |part: &str| if part.is_ascii() { part.len() } else { Plain::of(part).len() };
            *plain += stint.makes(part.len()).then(|| made(part))?;
            *typed += part.len();
            Some((*plain, *typed))
        });
        std::iter::once((0, 0)).chain(ends)
    }

    /// The same place in a line as it was typed. A letter may be longer or shorter once it is plain, or be two.
    fn typed(ends: impl Iterator<Item = (usize, usize)>, place: &Range<usize>) -> Range<usize> {
        let mut there = 0..0;
        for (plain, typed) in ends {
            if plain <= place.start {
                there.start = typed;
            }
            there.end = typed;
            if plain >= place.end {
                break;
            }
        }
        there
    }

    /// The part of a line around a place, from the start of a word to the end of one.
    fn around(line: &str, place: &Range<usize>) -> Range<usize> {
        let before = line.get(..place.start).unwrap_or_default();
        let after = line.get(place.end..).unwrap_or_default();
        let from = before.char_indices().rev().nth(Self::AROUND).map_or(0, |(at, _)| {
            let near = before.get(at..).unwrap_or_default();
            // The first word may be only the end of one.
            let mut words = near.unicode_word_indices().skip(1);
            words.next().map_or(place.start, |(start, _)| at + start)
        });
        let to = after.char_indices().nth(Self::AROUND).map_or(line.len(), |(at, _)| {
            let near = after.get(..at).unwrap_or_default();
            let last = near.split_word_bound_indices().next_back().map_or(0, |(start, _)| start);
            place.end + near.get(..last).unwrap_or_default().trim_end().len()
        });
        from..to
    }

    fn parts(line: &str, places: impl Iterator<Item = Range<usize>>) -> Vec<(bool, String)> {
        let mut parts = Vec::new();
        let mut at = 0;
        let mut add = |found: bool, from: usize, to: usize| {
            let text = line.get(from..to).filter(|text| !text.is_empty());
            parts.extend(text.map(|text| (found, text.to_owned())));
        };
        for place in places {
            add(false, at, place.start);
            add(true, place.start.max(at), place.end);
            at = at.max(place.end);
        }
        add(false, at, line.len());
        parts
    }

    /// Its text.
    #[must_use]
    pub fn text(&self) -> String {
        self.parts.iter().map(|(_, text)| text.as_str()).collect()
    }
}
