use model::{Record, Report};
use store::{Memory, Shelf, Store};

use crate::assemble::Known;
use crate::scan::Tree;

/// What one build leaves for the next: the pictures it made, in a store, and a record of its files, so a
/// rebuild redoes only what changed and its report says what did.
#[derive(Debug)]
pub struct Cache<S = Memory> {
    /// Where the copies of pictures are kept.
    pub(crate) shelf: Shelf<S>,
    /// What the last build held; `None` before the first.
    last: Option<Record>,
    /// The markdown it read; `None` when it keeps none.
    pub(crate) known: Option<Known>,
}

impl<S> Clone for Cache<S> {
    fn clone(&self) -> Self {
        Self { shelf: self.shelf.clone(), last: self.last.clone(), known: self.known.clone() }
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::on(Shelf::default())
    }
}

impl<S: Store> Cache<S> {
    /// A cache no build has filled, with what earlier ones left on `shelf`.
    #[must_use]
    pub fn on(shelf: Shelf<S>) -> Self {
        Self { shelf, last: None, known: None }
    }

    /// The same cache, going on from the build that left `last`.
    #[must_use]
    pub fn after(self, last: Option<Record>) -> Self {
        Self { last, ..self }
    }

    /// The same cache, which holds on to every text it reads and how it was drawn, for a process that builds one site
    /// again and again. That takes a few times the memory one build does.
    #[must_use]
    pub fn lasting(self) -> Self {
        Self { known: Some(Known::default()), ..self }
    }

    /// What the last build held; `None` before the first.
    #[must_use]
    pub fn last(&self) -> Option<&Record> {
        self.last.as_ref()
    }

    /// Where it keeps what it makes.
    #[must_use]
    pub fn shelf(&self) -> &Shelf<S> {
        &self.shelf
    }

    /// The finished report, each file against the last build, whose tree this one takes the place of.
    pub(crate) fn compare(&mut self, tree: &Tree, report: Report) -> Report {
        let now = tree.iter().map(|(path, blob)| (path.clone(), blob.hash)).collect();
        let (report, record) = report.since(self.last.as_ref(), &now);
        self.last = Some(record);
        report
    }
}
