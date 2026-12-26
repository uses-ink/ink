use std::cmp::Reverse;
use std::ops::Range;

use aho_corasick::AhoCorasick;
use memchr::memmem::Finder;
use model::Worded;

use super::Level;

/// Words that are looked for all at once: a text is gone through once, however many they are.
#[derive(Debug)]
pub struct Words {
    count: usize,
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
    /// Those of a text: each run that `within` says its letters are of. `None` when there are none.
    pub fn of(text: &str, within: impl Fn(char) -> bool) -> Option<Self> {
        let mut words: Vec<&str> = text.split(|letter| !within(letter)).filter(|word| !word.is_empty()).collect();
        words.sort_by_key(|word| (Reverse(word.len()), *word));
        words.dedup();
        let rare = Finder::new(words.first()?).into_owned();
        // It fails only for more words than can be typed in a field.
        Some(Self { count: words.len(), rare, all: AhoCorasick::new(&words).ok()? })
    }

    /// How many there are.
    pub fn count(&self) -> usize {
        self.count
    }

    /// Every place a text has one of them: which, where, and how.
    fn places<'t>(&'t self, text: &'t str) -> impl Iterator<Item = (usize, Range<usize>)> + 't {
        self.all.find_overlapping_iter(text).map(|found| (found.pattern().as_usize(), found.range()))
    }

    /// How a page has them, as good as its worst one, and whether one of them is so only below its
    /// [head](Worded::head); `None` when it lacks one.
    pub fn rank(&self, text: &str) -> Option<(Level, bool)> {
        self.rare.find(text.as_bytes())?;
        let over = text.match_indices('\n').nth(Worded::HEAD - 1).map_or(text.len(), |(end, _)| end);
        let mut had = vec![Had::default(); self.count];
        let mut whole = 0;
        for (word, place) in self.places(text) {
            let above = place.end <= over;
            // Nothing after this makes it better.
            if whole == self.count && !above {
                break;
            }
            let Some(had) = had.get_mut(word) else { continue };
            let done = had.best == Some(Level::Whole);
            if done && !above {
                continue;
            }
            had.see(Level::at(text, &place), above);
            whole += usize::from(!done && had.best == Some(Level::Whole));
        }
        let level = had.iter().try_fold(Level::Whole, |worst, had| Some(worst.max(had.best?)))?;
        Some((level, !had.iter().all(|had| had.above.is_some_and(|there| there <= level))))
    }

    /// Whether a line has the words at least as well as `level`, by how many of them it has.
    pub fn on(&self, line: &str, level: Level) -> usize {
        let mut had = vec![false; self.count];
        let mut count = 0;
        for (word, place) in self.places(line) {
            if let Some(had) = had.get_mut(word).filter(|had| !**had)
                && Level::at(line, &place) <= level
            {
                *had = true;
                count += 1;
                if count == self.count {
                    break;
                }
            }
        }
        count
    }

    /// The first place a line has one of the words at least as well as `level`, and the longest there.
    pub fn first(&self, line: &str, level: Level) -> Option<Range<usize>> {
        let places = self.places(line).filter(|(_, place)| Level::at(line, place) <= level);
        places.map(|(_, place)| place).min_by_key(|place| (place.start, Reverse(place.end)))
    }

    /// Every such place, in order.
    pub fn at(&self, line: &str, level: Level) -> Vec<Range<usize>> {
        let places = self.places(line).filter(|(_, place)| Level::at(line, place) <= level);
        let mut places: Vec<_> = places.map(|(_, place)| place).collect();
        places.sort_by_key(|place| (place.start, Reverse(place.end)));
        places
    }
}
