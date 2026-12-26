use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::sync::atomic::Ordering;

use model::{Path, Place};

use super::room::Held;
use super::{Found, Inbox};
use crate::error::Error;

impl Inbox {
    /// Makes a folder.
    ///
    /// # Errors
    /// When something is there already, the folder it goes in is not, or there is no room for it.
    pub fn folder(&self, path: &Path) -> exn::Result<(), Error> {
        self.make(&mut self.lock(), path)
    }

    /// Makes a folder and those above it, as far as they are not there.
    ///
    /// # Errors
    /// When a file is in the way, or there is no room for them. Then none of them is made.
    pub fn folders(&self, path: &Path) -> exn::Result<(), Error> {
        let mut held = self.lock();
        if self.files().is_file(path.as_str()) {
            exn::bail!(Error::Exists { path: path.as_str().into() });
        }
        self.chain(&mut held, Some(path.clone()))
    }

    /// Deletes a file.
    ///
    /// # Errors
    /// When it is not there, or is a folder.
    pub fn remove(&self, path: &Path) -> exn::Result<(), Error> {
        let mut held = self.lock();
        let found = self.find(&Place::At(path.clone()))?;
        if found.folder {
            exn::bail!(Error::Folder { path: path.as_str().into() });
        }
        self.change(path)?;
        self.files().remove_file(path.as_str()).map_err(|error| Self::unwritten(path, error))?;
        held.release(found.bytes);
        self.lost.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Deletes a file, or a folder with all that is in it.
    ///
    /// # Errors
    /// When it is not there, or not all of it could be deleted.
    pub fn prune(&self, path: &Path) -> exn::Result<(), Error> {
        if !self.find(&Place::At(path.clone()))?.folder {
            return self.remove(path);
        }
        self.emptied(&mut self.lock(), path)
    }

    /// Deletes a folder if what is under it is still as it was `shown`, looked at with the folder locked; `false` when not.
    ///
    /// # Errors
    /// As [`Self::prune`], and when it cannot be read.
    pub fn prune_as(&self, path: &Path, shown: &BTreeMap<Path, Found>) -> exn::Result<bool, Error> {
        let mut held = self.lock();
        if self.under(path)? != *shown {
            return Ok(false);
        }
        self.emptied(&mut held, path).map(|()| true)
    }

    fn emptied(&self, held: &mut Held, path: &Path) -> exn::Result<(), Error> {
        self.change(path)?;
        let within = || match self.files().open_dir(path.as_str()) {
            Ok(folder) => Held::count(&folder, path.as_str().into()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Held::default()),
            Err(error) => Err(Self::unread(&Place::At(path.clone()), error)),
        };
        let old = within()?;
        let gone = self.files().remove_dir_all(path.as_str()).map_err(|error| Self::unwritten(path, error));
        // Counted again, for some of it may be gone when the rest is not.
        self.lost.store(true, Ordering::Relaxed);
        let new = within()?;
        // The folder itself is one more.
        let folder = usize::from(gone.is_ok());
        held.files = held.files.saturating_sub(old.files.saturating_sub(new.files) + folder);
        held.bytes = held.bytes.saturating_sub(old.bytes.saturating_sub(new.bytes));
        gone
    }

    /// Deletes an empty folder.
    ///
    /// # Errors
    /// When it is not there, is a file, or holds something.
    pub fn clear(&self, path: &Path) -> exn::Result<(), Error> {
        let mut held = self.lock();
        let place = Place::At(path.clone());
        if self.find(&place)?.folder && !self.list(&place)?.is_empty() {
            exn::bail!(Error::Occupied { path: path.as_str().into() });
        }
        self.change(path)?;
        self.files().remove_dir(path.as_str()).map_err(|error| Self::unwritten(path, error))?;
        held.release(0);
        self.lost.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Whether a file that is not here yet could be given the name `to`; a file there is replaced if `over`.
    ///
    /// # Errors
    /// When something is in its way, or the folder it goes in is not there.
    pub fn vacant(&self, to: &Path, over: bool) -> exn::Result<(), Error> {
        let _held = self.lock();
        self.open_still(to.as_str())?;
        match self.find(&Place::At(to.clone())) {
            Ok(there) if !over || there.folder => exn::bail!(Error::Exists { path: to.as_str().into() }),
            Err(error) if !matches!(*error, Error::Missing { .. }) => Err(error),
            _ => self.above(to),
        }
    }

    /// Moves a file or a folder. A file at `to` is replaced if `over`.
    ///
    /// # Errors
    /// When there is nothing to move, or something in its way.
    pub fn rename(&self, from: &Path, to: &Path, over: bool) -> exn::Result<(), Error> {
        let mut held = self.lock();
        let moved = self.find(&Place::At(from.clone()))?;
        let there = match self.files().metadata(to.as_str()) {
            Ok(there) => Some(Found::of(&there)),
            // `above` says which it is.
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => None,
            Err(error) => return Err(Self::unread(&Place::At(to.clone()), error)),
        };
        if there.is_some_and(|there| !over || there.folder || moved.folder) {
            exn::bail!(Error::Exists { path: to.as_str().into() });
        }
        self.above(to)?;
        if moved.folder && std::iter::successors(to.parent(), Path::parent).any(|above| above == *from) {
            exn::bail!(Error::Write { path: to.as_str().into() });
        }
        Self::shallow(to, if moved.folder { self.height(from)? } else { 0 })?;
        self.change(to)?;
        self.names.change(from);
        let files = self.files();
        files.rename(from.as_str(), &files, to.as_str()).map_err(|error| Self::unwritten(to, error))?;
        if let Some(there) = there.filter(|_| from != to) {
            held.release(there.bytes);
        }
        self.came(to, there.is_some());
        Ok(())
    }

    fn make(&self, held: &mut Held, path: &Path) -> exn::Result<(), Error> {
        Self::shallow(path, 0)?;
        held.admit(self.room(), 1, 0)?;
        self.above(path)?;
        if self.files().exists(path.as_str()) {
            exn::bail!(Error::Exists { path: path.as_str().into() });
        }
        self.change(path)?;
        self.files().create_dir(path.as_str()).map_err(|error| Self::unwritten(path, error))?;
        held.files += 1;
        Ok(())
    }

    /// Makes sure that what goes to `path`, with `below` levels of its own under it, is not too deep: parts of ink and
    /// of the system walk a folder by calling themselves, and one deep enough would end the server.
    pub(super) fn shallow(path: &Path, below: usize) -> exn::Result<(), Error> {
        if path.depth().saturating_add(below) > Self::DEEPEST {
            exn::bail!(Error::Deep { path: path.as_str().into(), limit: Self::DEEPEST });
        }
        Ok(())
    }

    /// How many levels there are under a folder.
    fn height(&self, folder: &Path) -> exn::Result<usize, Error> {
        let (mut deepest, mut left) = (0, vec![(Place::At(folder.clone()), 1)]);
        while let Some((place, level)) = left.pop() {
            for (name, found) in self.list(&place)? {
                deepest = deepest.max(level);
                let inside = place.inside(&name).ok().filter(|_| found.folder);
                left.extend(inside.map(|path| (Place::At(path), level + 1)));
            }
        }
        Ok(deepest)
    }

    /// Makes sure that the folder something goes in is there.
    fn above(&self, path: &Path) -> exn::Result<(), Error> {
        let found = path.parent().map(|above| self.find(&Place::At(above))).transpose()?;
        if found.is_some_and(|above| !above.folder) {
            exn::bail!(Error::Missing { path: path.as_str().into() });
        }
        Ok(())
    }

    /// Makes `last` and the folders above it, as far as they are not there: all of them, or none when there is no room
    /// for all, so that what is refused leaves nothing behind.
    pub(super) fn chain(&self, held: &mut Held, last: Option<Path>) -> exn::Result<(), Error> {
        let all: Vec<Path> = std::iter::successors(last, Path::parent).collect();
        let missing: Vec<&Path> = all.iter().rev().filter(|path| !self.files().is_dir(path.as_str())).collect();
        held.admit(self.room(), missing.len(), 0)?;
        missing.into_iter().try_for_each(|path| self.make(held, path))
    }

    pub(super) fn unwritten(path: &Path, error: std::io::Error) -> exn::Exn<Error> {
        let path = path.as_str().into();
        let says = match error.kind() {
            // A file stands where one of the folders above it would be.
            ErrorKind::NotFound | ErrorKind::NotADirectory => Error::Missing { path },
            ErrorKind::AlreadyExists => Error::Exists { path },
            ErrorKind::DirectoryNotEmpty => Error::Occupied { path },
            _ => Error::Write { path },
        };
        exn::Exn::new(error).raise(says)
    }
}
