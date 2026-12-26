//! What is asked about a file by its name, which a file that is open for writing has too, though it is in the folder only
//! once it is closed: a program may delete or rename it before that.

use std::time::SystemTime;

use camino::Utf8Path;
use disk::Error;
use model::{Path, Place};
use russh_sftp::protocol::{Attrs, OpenFlags, SftpString, Status};

use super::attributes::Attributes;
use super::open::Open;
use super::{Reply, Sftp};

impl Sftp {
    /// Whether a file of this name is being written.
    fn writes(&self, path: &Path) -> bool {
        self.open.values().any(|(open, _)| open.draft().is_some_and(|draft| draft.path() == path))
    }

    /// What is at a path. A file being written is there for the session that writes it, as sshfs expects.
    pub(super) fn look(&self, id: u32, path: &SftpString) -> Reply<Attrs> {
        let place = Self::place(path)?;
        let draft = self.open.values().find_map(|(open, _)| match &place {
            Place::At(path) => open.draft().filter(|draft| draft.path() == path).map(disk::Draft::found),
            Place::Root => None,
        });
        let found = draft.map_or_else(|| Self::work(|| self.inbox.find(&place)), Ok);
        Ok(Attrs { id, attrs: Attributes::of(&found.map_err(|error| self.says(&error))?) })
    }

    /// Opens a file to read: as it is being written, if it is.
    pub(super) fn read_at(&self, path: &Path, flags: OpenFlags) -> exn::Result<Open, Error> {
        let draft = self.open.values().find_map(|(open, _)| open.draft().filter(|draft| draft.path() == path));
        match draft {
            Some(draft) => draft.reader().map(|file| Open::Read { file, path: path.clone() }),
            None => Open::file(&self.inbox, path, flags),
        }
    }

    /// Makes the file at a path so many bytes long.
    pub(super) fn resize(&mut self, id: u32, path: &Path, bytes: u64) -> Reply<Status> {
        if self.writes(path) {
            let drafts = self.open.values_mut().filter(|(open, _)| open.draft().is_some_and(|d| d.path() == path));
            let done = Self::work(|| drafts.map(|(open, _)| open.resize(bytes)).collect::<Reply<Vec<_>>>())?;
            return self.written(id, done.into_iter().collect());
        }
        let cut = || {
            let mut draft = self.inbox.draft(path)?;
            draft.load()?;
            draft.resize(bytes)?;
            draft.keep()
        };
        self.changed(id, Self::work(cut))
    }

    /// Says when what is at a path last changed. A folder has no such date to keep.
    pub(super) fn date(&self, path: &Path, changed: SystemTime) -> exn::Result<(), Error> {
        let mut drafts = self.open.values().filter_map(|(open, _)| open.draft()).filter(|draft| draft.path() == path);
        Self::work(|| {
            if let Some(draft) = drafts.next() {
                return draft.date(changed);
            }
            if self.inbox.find(&Place::At(path.clone()))?.folder { Ok(()) } else { self.inbox.date(path, changed) }
        })
    }

    /// Deletes a file, whether it is in the folder, being written, or both.
    pub(super) fn remove(&mut self, id: u32, path: &Path) -> Reply<Status> {
        let written = self.writes(path);
        let done = match Self::work(|| self.inbox.remove(path)) {
            Err(error) if written && matches!(*error, Error::Missing { .. }) => Ok(Self::fine(id)),
            done => self.changed(id, done),
        };
        if done.is_ok() {
            self.forget(path);
        }
        done
    }

    /// Deletes a folder with nothing in it, nor on its way there.
    pub(super) fn rmdir(&self, id: u32, path: &Path) -> Reply<Status> {
        let inside = |draft: &disk::Draft| Utf8Path::new(draft.path().as_str()).starts_with(path.as_str());
        if self.open.values().any(|(open, _)| open.draft().is_some_and(inside)) {
            return Err(self.refuse(&Error::Occupied { path: path.as_str().into() }.into()));
        }
        let cleared = Self::work(|| self.inbox.clear(path).and_then(|()| self.inbox.settle()));
        cleared.map_err(|error| self.refuse(&error))?;
        Ok(Self::fine(id))
    }

    /// Gives a file or a folder another name, and what is being written under it goes with it.
    pub(super) fn rename(&mut self, id: u32, from: &SftpString, to: &SftpString, over: bool) -> Reply<Status> {
        let (from, to) = (Self::path(from)?, Self::path(to)?);
        if !over && self.writes(&to) {
            return Err(self.refuse(&Error::Exists { path: to.as_str().into() }.into()));
        }
        let new = self.writes(&from)
            && Self::work(|| self.inbox.find(&Place::At(from.clone())))
                .is_err_and(|error| matches!(*error, Error::Missing { .. }));
        let done = if new {
            // Nothing of it is in the folder yet, so there is nothing to move and nothing to build.
            Self::work(|| self.inbox.vacant(&to, over)).map(|()| Self::fine(id)).map_err(|error| self.refuse(&error))?
        } else {
            self.changed(id, Self::work(|| self.inbox.rename(&from, &to, over)))?
        };
        if from != to {
            // What was open under the new name has none now.
            self.forget(&to);
            for (open, _) in self.open.values_mut() {
                if let Open::Write { draft, gone: false, .. } = open {
                    draft.follow(&from, &to);
                }
            }
        }
        Ok(done)
    }

    /// What is being written under this name has none from now on.
    fn forget(&mut self, path: &Path) {
        for (open, _) in self.open.values_mut() {
            if let Open::Write { draft, gone, .. } = open {
                *gone |= draft.path() == path;
            }
        }
    }
}
