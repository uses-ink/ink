//! Who a picture or file is for, as more pages are read.

use std::collections::BTreeSet;

use model::Route;

/// Who a picture or file is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Audience {
    /// Something on a page for everyone shows or links to it, or `unlinked` names it.
    Everyone,
    /// Only these drafts do, by where they are.
    Drafts(BTreeSet<Route>),
    /// Nothing does.
    Nobody,
}

impl Audience {
    /// Takes in that a page shows or links to it.
    pub(super) fn add(&mut self, on: On<'_>) {
        match (&mut *self, on) {
            (Self::Everyone, _) => {}
            (_, On::Everyone) => *self = Self::Everyone,
            (Self::Drafts(drafts), On::Draft(route)) => drafts.extend(route.cloned()),
            (Self::Nobody, On::Draft(route)) => *self = Self::Drafts(route.cloned().into_iter().collect()),
        }
    }
}

/// Whose page a text is.
#[derive(Debug, Clone, Copy)]
pub enum On<'r> {
    /// One for everyone.
    Everyone,
    /// A draft's, at its address when it has one.
    Draft(Option<&'r Route>),
}
