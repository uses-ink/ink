use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::Mark;
use super::marks::Found;
use crate::body::{Tag, Turn};
use crate::engine::Program;

/// The marks that close others.
pub struct Ends {
    /// Each by where the one it closes begins, with what kind that is and what is between its sides.
    of: BTreeMap<usize, (Mark, Range<usize>, Range<usize>)>,
    /// Where those begin that are turned already.
    used: BTreeSet<usize>,
}

impl Ends {
    /// Those in a text: each closes the nearest one before it of its name that is open, or of any when it says none.
    pub fn of(marks: &[Mark], text: &str) -> Self {
        let mut of = BTreeMap::new();
        for mark in marks.iter().copied().filter(|mark| mark.pairs()) {
            let mut open: BTreeMap<String, Vec<(usize, Range<usize>)>> = BTreeMap::new();
            // The same by where they begin, for one without a name closes the nearest of any.
            let mut names: BTreeMap<usize, String> = BTreeMap::new();
            for (at, inside, tag) in Self::tags(mark, text) {
                let Some(name) = tag.end() else {
                    // One that ends in itself opens nothing.
                    if mark == Mark::Extension && text.get(inside.clone()).is_some_and(|inside| inside.ends_with('/')) {
                        continue;
                    }
                    open.entry(tag.short().to_owned()).or_default().push((at.start, inside));
                    names.insert(at.start, tag.short().to_owned());
                    continue;
                };
                let last = names.last_key_value().map(|(_, last)| last.clone()).unwrap_or_default();
                if let Some((start, inside)) =
                    open.get_mut(if name.is_empty() { last.as_str() } else { name }).and_then(Vec::pop)
                {
                    names.remove(&start);
                    of.insert(start, (mark, inside, at));
                }
            }
        }
        Self { of, used: BTreeSet::new() }
    }

    /// The marks of a kind that call something, each with where it is. Of two that open before one closes it is the last, so that
    /// no text is read again for each.
    fn tags(mark: Mark, text: &str) -> impl Iterator<Item = (Range<usize>, Range<usize>, Tag)> {
        let (left, right) = mark.sides();
        let mut done = 0;
        std::iter::from_fn(move || {
            loop {
                let end = done + text.get(done..)?.find(right)?;
                let last = |sign: &'static str| Some((done + text.get(done..end)?.rfind(sign)?, sign));
                let (open, close) = (last(left), mark.ends().and_then(last));
                done = end + right.len();
                let tag = |(start, sign): (usize, &str)| {
                    let inside = start + sign.len()..end;
                    let called = text.get(inside.clone())?;
                    let tag = if Some(sign) == mark.ends() { Some(Tag::closing(called)) } else { Tag::read(called) };
                    Some((start..done, inside, tag?))
                };
                let start = open.max(close);
                if let Some(found) = start.and_then(tag) {
                    return Some(found);
                }
            }
        })
    }

    /// The one that closes `open`.
    pub fn close(&self, open: &Found) -> Option<Range<usize>> {
        self.of.get(&open.at.start).map(|(.., end)| end.clone())
    }

    /// What is left out by a program that reads its marks in code too, and is in none of what was `read` here or `held` back.
    pub fn unread(
        &self,
        program: &dyn Program,
        text: &str,
        read: &[Range<usize>],
        held: &[Range<usize>],
    ) -> BTreeSet<String> {
        let within = |all: &[Range<usize>], at: usize| {
            all.get(all.partition_point(|one| one.end <= at)).is_some_and(|one| one.start <= at)
        };
        let mut unread = BTreeSet::new();
        let mut done = 0;
        for (start, (mark, inside, end)) in self.of.iter().filter(|(_, (mark, ..))| *mark != Mark::Extension) {
            if *start < done || within(read, *start) {
                continue;
            }
            let called = text.get(inside.clone()).unwrap_or_default();
            match program.turn(*mark, called) {
                turn if program.shows(&turn) => {}
                Turn::Keep => done = end.end,
                Turn::Drop => unread.extend(Tag::read(called).map(|tag| tag.name)),
                // Liquid runs in code as well, and what this one leaves out is not known.
                Turn::Leave if *mark == Mark::Run && !within(held, *start) => {
                    unread.extend(Tag::read(called).and_then(|tag| tag.told()));
                }
                _ => {}
            }
        }
        unread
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
