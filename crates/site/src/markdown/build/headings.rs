use std::collections::{BTreeMap, BTreeSet};

use model::{Anchor, Level};

/// The headings of one file so far.
#[derive(Default)]
pub struct Headings {
    /// The level of the last one.
    last: Option<Level>,
    /// The levels a skipped heading was told it could have.
    told: BTreeSet<Level>,
    /// Every anchor used, with the number to try next when it is wanted again.
    anchors: BTreeMap<Anchor, usize>,
}

impl Headings {
    /// Takes the next heading.
    ///
    /// # Errors
    /// The deepest level it could have, when it skips one; once for each, for whoever writes `####` under `##` does so all through.
    pub fn follow(&mut self, level: Level) -> Result<(), Level> {
        let next = Level::under(self.last);
        self.last = Some(level);
        if level > next && self.told.insert(next) { Err(next) } else { Ok(()) }
    }

    /// The heading's anchor: its slug, or the slug numbered from 2 until it is one no heading has yet.
    pub fn anchor(&mut self, text: &str) -> Anchor {
        let plain = Anchor::from_text(text);
        let mut anchor = plain.clone();
        while self.anchors.contains_key(&anchor) {
            let next = self.anchors.entry(plain.clone()).or_insert(2);
            anchor = plain.numbered(*next);
            *next += 1;
        }
        self.anchors.insert(anchor.clone(), 2);
        anchor
    }
}
