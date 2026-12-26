use model::{Path, Record, Report, Route, Tells};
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
    /// What the next reports are to tell.
    tells: Tells,
    /// The markdown it read; `None` when it keeps none.
    pub(crate) known: Option<Known>,
}

impl<S> Clone for Cache<S> {
    fn clone(&self) -> Self {
        Self { shelf: self.shelf.clone(), last: self.last.clone(), tells: self.tells, known: self.known.clone() }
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
        Self { shelf, last: None, tells: Tells::News, known: None }
    }

    /// The same cache, going on from the build that left `last`.
    #[must_use]
    pub fn after(self, last: Option<Record>) -> Self {
        Self { last, ..self }
    }

    /// The same cache, whose next reports tell this. One that tells no news leaves it for the next that does, and one
    /// that tells all does so against no build; what was published is known to each.
    #[must_use]
    pub fn telling(self, tells: Tells) -> Self {
        Self { tells, ..self }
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
    /// `published` holds the address of each JPEG on the site, by the file it is of.
    pub(crate) fn compare<'a>(
        &mut self,
        tree: &Tree,
        report: Report,
        published: impl IntoIterator<Item = (&'a Path, &'a Route)>,
    ) -> Report {
        let now = tree.iter().map(|(path, blob)| (path.clone(), blob.hash)).collect();
        let before = self.last.take();
        let told = before.as_ref().filter(|_| self.tells != Tells::All);
        let (report, mut record) = report.since(told, &now);
        record.promise(before.as_ref(), published);
        self.last = Some(match before {
            Some(mut heard) if self.tells != Tells::News => {
                heard.promise(Some(&record), []);
                heard
            }
            _ => record,
        });
        report
    }
}
