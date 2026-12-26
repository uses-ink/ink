//! What the host does with writers' domains.

use jiff::Timestamp;
use model::{Front, Handle};

use super::Fronts;
use crate::error::Error;
use crate::front::{Found, State, Tie};
use crate::kept::{All, Kept};

impl Fronts {
    /// Takes a name from whoever has or wishes for it, who is told, and has their sites built again.
    ///
    /// # Errors
    /// When something cannot be read or written.
    pub fn remove(&self, name: &str, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        self.take(|held| held == name, &Found::Removed, now)
    }

    /// Never serves a name, nor any under it, and takes it from whoever has it. The block is written first, so it may
    /// hold although this fails.
    ///
    /// # Errors
    /// When something cannot be read or written.
    pub fn block(&self, name: &str, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        Kept::at(self.layout.blocked().join(name)).create(&())?;
        let under = |held: &str| held == name || held.strip_suffix(name).is_some_and(|rest| rest.ends_with('.'));
        self.take(under, &Found::Blocked, now)
    }

    /// Lifts a block; `false` when there was none.
    ///
    /// # Errors
    /// When it cannot be deleted.
    pub fn unblock(&self, name: &str) -> exn::Result<bool, Error> {
        Kept::<()>::at(self.layout.blocked().join(name)).delete()
    }

    /// Stops serving the names of a kind the host has switched off, at once and with no look. They stay in their
    /// writers' books, and are proven anew once switched on. `again` has their sites built again, which a start that
    /// builds every site anyway has no use for.
    ///
    /// # Errors
    /// When something cannot be read or written.
    pub fn rest(&self, off: impl Fn(&Front) -> bool, again: bool, now: Timestamp) -> exn::Result<(), Error> {
        let writers = self.writers()?;
        if writers.there.is_empty() {
            return writers.whole().map(drop);
        }
        let _change = self.change()?;
        let books = writers.each(|handle| Ok(Some((self.book(&handle)?, handle))));
        for (mut book, handle) in books.there {
            let before = book.clone();
            for tie in book.tie.iter_mut().chain(&mut book.next) {
                if tie.state != State::Taken && off(&tie.name) {
                    self.drop_names(&handle, tie)?;
                    tie.rest(now);
                } else if let Some(twin) = tie.name.twin().filter(|twin| tie.twin && off(twin)) {
                    self.let_go(&twin, &handle)?;
                    tie.twin = false;
                }
            }
            if book != before {
                self.keep(&handle, &book)?;
                if again {
                    self.due(&handle, now)?;
                }
            }
        }
        All::<()> { there: Vec::new(), bad: books.bad }.whole().map(drop)
    }

    /// Each name stays in its writer's book for a while, so that they are told why it is gone.
    fn take(&self, which: impl Fn(&str) -> bool, why: &Found, now: Timestamp) -> exn::Result<Vec<Handle>, Error> {
        let _change = self.change()?;
        let mut taken = Vec::new();
        let books = self.writers()?.each(|handle| Ok(Some((self.book(&handle)?, handle))));
        for (mut book, handle) in books.there {
            let before = book.clone();
            for tie in book.tie.iter_mut().chain(&mut book.next) {
                if tie.state != State::Taken && which(tie.name.as_str()) {
                    self.drop_names(&handle, tie)?;
                    *tie = Tie { state: State::Taken, found: Some(why.clone()), ..Tie::new(tie.name.clone(), now) };
                } else if let Some(twin) = tie.name.twin().filter(|twin| tie.twin && which(twin.as_str())) {
                    self.let_go(&twin, &handle)?;
                    tie.twin = false;
                }
            }
            if book != before {
                self.keep(&handle, &book)?;
                self.due(&handle, now)?;
                taken.push(handle);
            }
        }
        // From everyone else it is taken; of one who cannot be read it is not known.
        All { there: taken, bad: books.bad }.whole()
    }
}
