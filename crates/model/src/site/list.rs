use crate::{Route, Site, WritingId};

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

impl Site {
    /// Every list of writings: that of the home page, of each section and of each tag.
    pub fn lists(&self) -> impl Iterator<Item = &List> {
        let sections = self.sections.iter().map(|section| &section.writings);
        std::iter::once(&self.home.posts).chain(sections).chain(self.tags.iter().filter_map(|tag| tag.list.as_ref()))
    }

    /// Whether its pages lead to where it is searched: it can be, and one of its lists goes on on a second page. A site
    /// whose lists are each on one page is seen whole.
    #[must_use]
    pub fn sought(&self) -> bool {
        self.search && self.lists().any(|list| list.leaves.len() > 1)
    }
}
