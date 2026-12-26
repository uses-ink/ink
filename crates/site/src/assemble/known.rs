use std::collections::BTreeMap;
use std::sync::Arc;

use model::math::Notation;
use model::{Address, Diagnostic, Fate, Hash, Path};

use super::card;
use super::picture::Pictures;
use super::said::Said;
use crate::markdown::{Markdown, Reader};

/// The markdown files and the pictures earlier builds read, for the next that finds them as they were.
#[derive(Debug, Clone, Default)]
pub struct Known {
    rules: Option<Rules>,
    last: BTreeMap<Path, File>,
    now: BTreeMap<Path, File>,
    /// The pictures it served.
    pub pictures: Pictures,
    /// The cards of its pages.
    pub cards: card::Known,
}

/// What came of reading a file, whatever else is on the site.
#[derive(Debug, Clone)]
pub enum Outcome {
    /// What it says.
    Said(Arc<Said>),
    /// It is no part of the site.
    Left(Fate),
}

/// One file as it was read.
#[derive(Debug, Clone)]
pub struct File {
    /// The hash of its bytes.
    pub hash: Hash,
    /// What its formulas are in, unless it says so itself.
    pub notation: Notation,
    /// What came of it.
    pub outcome: Outcome,
    /// What there was to say of it.
    pub notes: Vec<Diagnostic>,
}

/// What a [`Reader`] goes by for every file of a site.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rules {
    address: Address,
    markdown: Markdown,
    front: usize,
    drafts: bool,
}

impl Known {
    /// A build that reads with `reader` begins. What was read by other rules is forgotten.
    pub fn begin(&mut self, reader: Reader<'_>) {
        let Reader { markdown, address, front, drafts, text: _, cuts: _ } = reader;
        let markdown = Markdown { notation: Notation::default(), ..markdown };
        let rules = Some(Rules { address: address.clone(), markdown, front, drafts });
        // A build that came to nothing read some of them.
        self.last.append(&mut self.now);
        if self.rules != rules {
            *self = Self {
                rules,
                pictures: std::mem::take(&mut self.pictures),
                cards: std::mem::take(&mut self.cards),
                ..Self::default()
            };
        }
    }

    /// The build has read all it will: what it had no use for is forgotten.
    pub fn end(&mut self) {
        self.last = std::mem::take(&mut self.now);
    }

    /// The file at `path` as it was read, if it held what has this hash.
    pub fn find(&self, path: &Path, hash: Hash, notation: Notation) -> Option<File> {
        self.last.get(path).filter(|file| file.hash == hash && file.notation == notation).cloned()
    }

    /// Holds on to a file for the next build.
    pub fn keep(&mut self, path: &Path, file: File) {
        self.now.insert(path.clone(), file);
    }
}
