use crate::{Route, WritingId};

/// Writings in order, on as many pages as they take.
#[derive(Debug, Clone)]
pub struct List {
    /// Its pages: the first where the list lives, even when it is empty.
    pub leaves: Vec<Leaf>,
}

/// One page of a list.
#[derive(Debug, Clone)]
pub struct Leaf {
    /// Where it lives.
    pub route: Route,
    /// The writings on it.
    pub ids: Vec<WritingId>,
}

impl List {
    /// Every writing of it, in order.
    pub fn ids(&self) -> impl Iterator<Item = WritingId> {
        self.leaves.iter().flat_map(|leaf| leaf.ids.iter().copied())
    }
}
