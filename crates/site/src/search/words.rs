use std::cmp::Reverse;
use std::ops::{ControlFlow, Range};

use aho_corasick::AhoCorasick;
use memchr::memmem::Finder;
use model::Worded;
use unicode_normalization::char::is_combining_mark;

use super::{Level, Stint};

/// Words that are looked for all at once: a text is gone through once, however many they are.
#[derive(Debug)]
pub struct Words {
    count: usize,
    /// How many bytes the longest has.
    longest: usize,
    /// The longest, which is in the fewest texts: one that lacks it is not gone through at all.
    rare: Finder<'static>,
    all: AhoCorasick,
}

/// How a text has a word: in its [head](Worded::head), and anywhere.
#[derive(Debug, Clone, Copy, Default)]
struct Had {
    above: Option<Level>,
    best: Option<Level>,
}

impl Had {
    fn see(&mut self, level: Level, above: bool) {
        let better = |old: Option<Level>| Some(old.map_or(level, |old| old.min(level)));
        self.best = better(self.best);
        if above {
            self.above = better(self.above);
        }
    }
}

impl Words {
    /// How many bytes of a text are gone through at once.
    const PIECE: usize = Stint::WORK / 4;
    /// What a place counts where a word is, to tell [how](Level::at) it is there.
    const PLACE: usize = 256;

    /// Whether a letter is of a word, in what is typed and in what is searched: any other sign stands between two.
    pub fn letter(letter: char) -> bool {
        letter.is_alphanumeric() || is_combining_mark(letter)
    }

    /// Those of a text: each run of [letters](Self::letter). `None` when there are none.
    pub fn of(text: &str) -> Option<Self> {
        let mut words: Vec<&str> = text.split(|letter| !Self::letter(letter)).filter(|word| !word.is_empty()).collect();
        words.sort_by_key(|word| (Reverse(word.len()), *word));
        words.dedup();
        let first = words.first()?;
        let (longest, rare) = (first.len(), Finder::new(first).into_owned());
        // It fails only for more words than can be typed in a field.
        Some(Self { count: words.len(), longest, rare, all: AhoCorasick::new(&words).ok()? })
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The pieces of a text as long as there is time for them, each with where it starts. A word that begins in one and ends
    /// in the next is whole in the first.
    fn pieces<'t>(&self, text: &'t str, stint: &Stint<'_>) -> impl Iterator<Item = (usize, &'t [u8])> {
        let (bytes, more) = (text.as_bytes(), self.longest.saturating_sub(1));
        let pieces = (0..bytes.len()).step_by(Self::PIECE).map_while(move |start| {
            let end = bytes.len().min(start.saturating_add(Self::PIECE).saturating_add(more));
            Some((start, bytes.get(start..end)?))
        });
        pieces.take_while(|(_, piece)| stint.goes(piece.len().saturating_add(Self::PLACE)))
    }

    /// Shows every place a text has one of them, which and where, until `see` has enough or the time is over.
    fn each(&self, text: &str, stint: &Stint<'_>, mut see: impl FnMut(usize, Range<usize>) -> ControlFlow<()>) {
        let _ = self.pieces(text, stint).try_for_each(|(start, piece)| {
            let here = self.all.find_overlapping_iter(piece).filter(|found| found.start() < Self::PIECE);
            here.take_while(|_| stint.goes(Self::PLACE))
                .try_for_each(|found| see(found.pattern().as_usize(), start + found.start()..start + found.end()))
        });
    }

    /// How a page has them, as good as its worst one, and whether one of them is so only below its
    /// [head](Worded::head); `None` when it lacks one. When the time ends before the page does it is as far as was read.
    pub fn rank(&self, text: &str, stint: &Stint<'_>) -> Option<(Level, bool)> {
        self.pieces(text, stint).find(|(_, piece)| self.rare.find(piece).is_some())?;
        let over = text.match_indices('\n').nth(Worded::HEAD - 1).map_or(text.len(), |(end, _)| end);
        let mut had = vec![Had::default(); self.count];
        let mut whole = 0;
        self.each(text, stint, |word, place| {
            let above = place.end <= over;
            // Nothing after this makes it better.
            if whole == self.count && !above {
                return ControlFlow::Break(());
            }
            let Some(had) = had.get_mut(word) else { return ControlFlow::Continue(()) };
            let done = had.best == Some(Level::Whole);
            if !done || above {
                had.see(Level::at(text, &place), above);
                whole += usize::from(!done && had.best == Some(Level::Whole));
            }
            ControlFlow::Continue(())
        });
        let level = had.iter().try_fold(Level::Whole, |worst, had| Some(worst.max(had.best?)))?;
        Some((level, !had.iter().all(|had| had.above.is_some_and(|there| there <= level))))
    }

    /// Whether a line has the words at least as well as `level`, by how many of them it has.
    pub fn on(&self, line: &str, level: Level, stint: &Stint<'_>) -> usize {
        let mut had = vec![false; self.count];
        let mut count = 0;
        self.each(line, stint, |word, place| {
            if let Some(had) = had.get_mut(word).filter(|had| !**had)
                && Level::at(line, &place) <= level
            {
                *had = true;
                count += 1;
            }
            if count == self.count { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
        });
        count
    }

    /// Every place a line has one of the words at least as well as `level`, in order, the longest of those that start as one
    /// first.
    pub fn at(&self, line: &str, level: Level, stint: &Stint<'_>) -> Vec<Range<usize>> {
        let mut places = Vec::new();
        self.each(line, stint, |_, place| {
            if Level::at(line, &place) <= level {
                places.push(place);
            }
            ControlFlow::Continue(())
        });
        places.sort_by_key(|place| (place.start, Reverse(place.end)));
        places
    }

    /// The first of them. None that ends a longest word later starts before it.
    pub fn first(&self, line: &str, level: Level, stint: &Stint<'_>) -> Option<Range<usize>> {
        let mut first: Option<Range<usize>> = None;
        self.each(line, stint, |_, place| {
            if first.as_ref().is_some_and(|first| place.end > first.end.saturating_add(self.longest)) {
                return ControlFlow::Break(());
            }
            let better = first
                .as_ref()
                .is_none_or(|first| (place.start, Reverse(place.end)) < (first.start, Reverse(first.end)));
            if better && Level::at(line, &place) <= level {
                first = Some(place);
            }
            ControlFlow::Continue(())
        });
        first
    }
}
