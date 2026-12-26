use std::collections::BTreeMap;

use model::Hash;

use super::work::Served;
use crate::host::Shrink;

/// The pictures of the last build that have all their copies, for the next: to read one, clean it and look for its copies
/// takes longer than all else of a build that changes a word.
#[derive(Debug, Clone, Default)]
pub struct Pictures {
    shrink: Option<Shrink>,
    last: BTreeMap<Hash, Served>,
}

impl Pictures {
    /// A build that shrinks like this begins. What was shrunk otherwise is forgotten.
    pub fn begin(&mut self, shrink: &Shrink) {
        if self.shrink.as_ref() != Some(shrink) {
            *self = Self { shrink: Some(shrink.clone()), last: BTreeMap::new() };
        }
    }

    /// The one that holds what has this hash, wherever in the folder it is.
    pub fn find(&self, hash: Hash) -> Option<Served> {
        self.last.get(&hash).cloned()
    }

    /// The build is done with these; what else was kept is forgotten.
    pub fn end(&mut self, served: BTreeMap<Hash, Served>) {
        self.last = served;
    }
}
