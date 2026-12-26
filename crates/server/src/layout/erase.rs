//! What goes when a writer does.

use std::io::ErrorKind;

use camino::{Utf8Path, Utf8PathBuf};
use disk::{Hold, Unheld, whole};
use exn::{ErrorExt as _, ResultExt};
use model::Handle;
use strum::VariantArray as _;

use super::Layout;
use super::writer::Own;
use crate::error::Error;
use crate::front::Fronts;
use crate::kept::{All, Kept};

impl Layout {
    /// Deletes a writer's site, that a build of it is due, and their domain. `false` when not all of the site is off the
    /// disk yet: it is in no one's way, and goes with [`Self::clear`].
    ///
    /// # Errors
    /// When it cannot be deleted.
    pub fn unpublish(&self, handle: &Handle) -> exn::Result<bool, Error> {
        Kept::<()>::at(self.ahead(handle)).delete()?;
        Kept::<()>::at(self.due(handle)).delete()?;
        let site = Self::discard(&self.site(handle), &self.scratch())?;
        let gone = site.is_none_or(|site| Self::wipe(&site));
        // Their domain is free again. Last, for it waits for who else changes domains, and may give up.
        Fronts::new(self.clone()).release(handle)?;
        Ok(gone)
    }

    /// The right to move or delete what a writer sent, which an undo takes too; `None` when there is nothing of theirs.
    pub(crate) fn hold(&self, handle: &Handle) -> exn::Result<Option<Hold>, Error> {
        match self.places(handle).hold() {
            Ok(hold) => Ok(Some(hold)),
            Err(Unheld::Failed(error)) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(Unheld::Failed(error)) => Err(error).or_raise(|| Error::Keep { path: self.writer(handle) }),
            Err(Unheld::Taken) => {
                tracing::warn!(%handle, "something else keeps this writer's files, and they are left as they are");
                Err(disk::Error::Changing.raise().raise(Error::Keep { path: self.writer(handle) }))
            }
        }
    }

    /// Deletes all there is of a writer but their keys and what is known of them. The hold keeps an undo of theirs out.
    /// `false` as for [`Self::unpublish`].
    ///
    /// # Errors
    /// When something cannot be taken from its place.
    pub fn erase(&self, _hold: &Hold, handle: &Handle) -> exn::Result<bool, Error> {
        let mut all = self.unpublish(handle)?;
        let mut theirs = vec![self.made(handle)];
        theirs.extend(Own::VARIANTS.iter().filter(|what| !what.stays()).map(|what| self.own(handle, *what)));
        for path in self.others(handle)? {
            if path.file_name().is_some_and(whole::half) {
                theirs.push(path);
            } else {
                // Of a newer server, or the host's own: this one cannot tell whether it is to go.
                tracing::error!(%handle, %path, "a writer is gone, and this is left: ink does not know what it is");
            }
        }
        // All out of their places first, which is soon done; then off the disk.
        let into = self.scratch();
        let mut moved = Vec::new();
        for path in theirs {
            moved.extend(Self::discard(&path, &into)?);
        }
        for path in moved {
            all &= Self::wipe(&path);
        }
        Ok(all)
    }

    /// What is in a writer's folder and no kind of thing that ink keeps there. Each kind says whether it goes with them.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn others(&self, handle: &Handle) -> exn::Result<Vec<Utf8PathBuf>, Error> {
        let own = self.writer(handle);
        let failed = || Error::Keep { path: own.clone() };
        let entries = match own.read_dir_utf8() {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries.or_raise(failed)?,
        };
        let mut others = Vec::new();
        for entry in entries {
            let entry = entry.or_raise(failed)?;
            if entry.file_name().parse::<Own>().is_err() {
                others.push(entry.into_path());
            }
        }
        Ok(others)
    }

    /// Deletes what stops left half written, of the server and of each of these. For a start.
    pub fn sweep(&self, all: &[Handle]) -> All<()> {
        let own = [self.root().to_owned(), self.keys(), self.labels(), self.invites(), self.names(), self.blocked()];
        let folders = own.into_iter().chain([self.writers(), self.scratch(), self.dues(), self.aheads()]);
        let mut swept = All::default();
        for path in folders.chain(all.iter().map(|handle| self.writer(handle))) {
            swept.take(whole::sweep(&path).map(Some).or_raise(|| Error::Keep { path }));
        }
        swept
    }

    /// Deletes the folder of one of whom nothing is known, if nothing is in it: whoever wanted the name got no further.
    ///
    /// # Errors
    /// When it cannot be deleted.
    pub fn vacate(&self, handle: &Handle) -> exn::Result<(), Error> {
        let path = self.writer(handle);
        match std::fs::remove_dir(&path) {
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty) => Ok(()),
            gone => gone.or_raise(|| Error::Keep { path }),
        }
    }

    /// Takes a file or a folder from its place in one step, into `into` on the same file system, under a name that is no
    /// writer's and that a sweep deletes; `None` when there is none. An upload or a build that has it open writes on where
    /// it went, so nothing it does keeps it in place.
    pub(crate) fn discard(path: &Utf8Path, into: &Utf8Path) -> exn::Result<Option<Utf8PathBuf>, Error> {
        let failed = || Error::Keep { path: path.to_owned() };
        match path.symlink_metadata() {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            there => there.map(drop).or_raise(failed)?,
        }
        Self::make(into)?;
        let to = into.join(format!("{}{:016x}", whole::HALF, rand::random::<u64>()));
        match std::fs::rename(path, &to) {
            // Gone meanwhile, by another who does the same.
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            moved => moved.map(|()| Some(to)).or_raise(failed),
        }
    }

    /// Deletes what was [discarded](Self::discard); whether all of it went. What did not is logged, and left to a sweep.
    pub(crate) fn wipe(path: &Utf8Path) -> bool {
        let gone = match path.symlink_metadata() {
            Ok(there) if there.is_dir() => std::fs::remove_dir_all(path),
            there => there.and_then(|_| std::fs::remove_file(path)),
        };
        let gone = gone.or_else(|error| if path.symlink_metadata().is_err() { Ok(()) } else { Err(error) });
        if let Err(error) = &gone {
            tracing::warn!(%path, %error, "deleted, but not all of it is off the disk yet");
        }
        gone.is_ok()
    }

    /// Deletes what was discarded and is on the disk still. A start does so too, with [`Self::sweep`].
    ///
    /// # Errors
    /// When some of it cannot be deleted.
    pub fn clear(&self) -> exn::Result<(), Error> {
        let path = self.scratch();
        whole::sweep(&path).or_raise(|| Error::Keep { path })
    }
}

#[cfg(test)]
mod tests;
