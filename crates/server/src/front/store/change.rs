//! What changes the files of domains: the writes, and the lock the server and the host's commands take for them.

use std::fs::File;

use disk::{Hold, Lock, Unheld};
use exn::{ErrorExt as _, ResultExt};
use model::{Front, Handle};

use super::{Fronts, Whose};
use crate::error::Error;
use crate::front::{Book, Tie};
use crate::layout::Layout;
use crate::writers::Writers;

/// Held by a lock on a file, which a thread and a process of its own each have to wait for.
pub(super) fn hold(layout: &Layout, lock: Lock) -> exn::Result<Hold, Error> {
    let path = layout.root().join("domains.lock");
    Layout::make(layout.root())?;
    let failed = || Error::Keep { path: path.clone() };
    let file = File::options().create(true).append(true).open(&path).or_raise(failed)?;
    match lock.alone(file) {
        Ok(held) => Ok(held),
        Err(Unheld::Failed(error)) => Err(error).or_raise(failed),
        Err(Unheld::Taken) => Err(disk::Error::Changing.raise().raise(failed())),
    }
}

impl Fronts {
    /// Keeps a writer's book.
    pub(crate) fn keep(&self, handle: &Handle, book: &Book) -> exn::Result<(), Error> {
        if *book == Book::default() {
            return self.kept(handle).delete().map(drop);
        }
        self.kept(handle).replace(book)
    }

    pub(crate) fn hold(&self, name: &Front, handle: &Handle) -> exn::Result<(), Error> {
        self.index(name).replace(&Whose(handle.clone()))
    }

    /// Takes the file of a name away if it is this writer's.
    pub(crate) fn let_go(&self, name: &Front, handle: &Handle) -> exn::Result<(), Error> {
        if self.holder(name)?.as_ref() == Some(handle) {
            self.index(name).delete()?;
        }
        Ok(())
    }

    /// Lets go of a name and of its twin.
    pub(crate) fn drop_names(&self, handle: &Handle, tie: &Tie) -> exn::Result<(), Error> {
        self.let_go(&tie.name, handle)?;
        tie.name.twin().map_or(Ok(()), |twin| self.let_go(&twin, handle))
    }

    /// Forgets all there is of a writer's domains; the name they had.
    ///
    /// # Errors
    /// When something cannot be deleted.
    pub fn release(&self, handle: &Handle) -> exn::Result<Option<Front>, Error> {
        let book = self.book(handle)?;
        if book == Book::default() {
            return Ok(None);
        }
        let _change = self.change()?;
        self.forget(handle)
    }

    /// The same, for one who holds the [lock](Self::change) already.
    pub(crate) fn forget(&self, handle: &Handle) -> exn::Result<Option<Front>, Error> {
        let book = self.book(handle)?;
        if let Some(tie) = &book.tie {
            self.drop_names(handle, tie)?;
        }
        self.kept(handle).delete()?;
        Ok(book.tie.map(|tie| tie.name))
    }

    /// Whether the writer was closed, or left.
    pub(crate) fn gone(&self, handle: &Handle) -> exn::Result<bool, Error> {
        let writer = Writers::new(self.layout.clone()).find(handle)?;
        Ok(writer.is_some_and(|writer| writer.gone.is_some()))
    }
}

#[cfg(test)]
#[path = "../../../tests/ssh/held.rs"]
mod held;

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use camino::Utf8PathBuf;
    use disk::Lock;

    use super::held::Held;
    use super::{Error, Fronts, Layout};

    #[test]
    fn one_who_is_stopped_while_they_change_domains_is_given_up_on() {
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
        let fronts = Fronts::new(layout.clone()).waiting(Lock::within(Duration::from_millis(100)));
        drop(fronts.change().unwrap());
        let other = Held::lock(layout.root().join("domains.lock").as_str());
        let kept_out = fronts.change().unwrap_err();
        assert!(Error::changing(&kept_out), "{kept_out:?}");
        drop(other);
        fronts.change().unwrap();
    }
}
