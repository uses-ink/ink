use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::Mark;
use super::marks::Found;
use crate::body::Tag;

/// The marks that close others.
pub struct Ends {
    /// Each by where the one it closes begins.
    of: BTreeMap<usize, Range<usize>>,
    /// Where those begin that are turned already.
    used: BTreeSet<usize>,
}

impl Ends {
    /// Those in a text: each closes the nearest one before it of its name that is open, or of any when it says none.
    pub fn of(marks: &[Mark], text: &str) -> Self {
        let mut of = BTreeMap::new();
        for mark in marks.iter().copied().filter(|mark| mark.pairs()) {
            let mut open: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            // The same by where they begin, for one without a name closes the nearest of any.
            let mut names: BTreeMap<usize, String> = BTreeMap::new();
            for (at, tag) in Self::tags(mark, text) {
                let Some(name) = tag.end() else {
                    open.entry(tag.short().to_owned()).or_default().push(at.start);
                    names.insert(at.start, tag.short().to_owned());
                    continue;
                };
                let last = names.last_key_value().map(|(_, last)| last.clone()).unwrap_or_default();
                if let Some(start) = open.get_mut(if name.is_empty() { last.as_str() } else { name }).and_then(Vec::pop)
                {
                    names.remove(&start);
                    of.insert(start, at);
                }
            }
        }
        Self { of, used: BTreeSet::new() }
    }

    /// The marks of a kind that call something, each with where it is. Of two that open before one closes it is the last, so that
    /// no text is read again for each.
    fn tags(mark: Mark, text: &str) -> impl Iterator<Item = (Range<usize>, Tag)> {
        let (left, right) = mark.sides();
        let mut done = 0;
        std::iter::from_fn(move || {
            loop {
                let end = done + text.get(done..)?.find(right)?;
                let start = text.get(done..end)?.rfind(left).map(|at| done + at);
                done = end + right.len();
                let tag = |start: usize| Some((start..done, Tag::read(text.get(start + left.len()..end)?)?));
                if let Some(found) = start.and_then(tag) {
                    return Some(found);
                }
            }
        })
    }

    /// The one that closes `open`.
    pub fn close(&self, open: &Found) -> Option<Range<usize>> {
        self.of.get(&open.at.start).cloned()
    }

    /// Takes one as turned.
    pub fn take(&mut self, end: &Range<usize>) {
        self.used.insert(end.start);
    }

    /// Whether this is one that is turned.
    pub fn taken(&self, found: &Found) -> bool {
        self.used.contains(&found.at.start)
    }
}
