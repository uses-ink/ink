//! What a folder holds, set aside under second names, to be read for as long as it takes while the folder changes on.

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

use camino::Utf8Path;
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use tempfile::TempDir;

use crate::listed::Listed as _;
use crate::whole;

/// A folder of second names for files, which take no room and hold what they held: a file that was sent is never changed
/// where it is, only replaced. It is deleted when dropped, and by a sweep once whoever made it is gone.
#[derive(Debug)]
pub struct Snapshot {
    folder: TempDir,
    /// Keeps sweeps off, in this program and others.
    _lock: File,
}

impl Snapshot {
    /// The name a file has for the moment between two places.
    const NEXT: &str = "next";

    /// An empty one in `scratch`, which is on the file system of what will be taken.
    ///
    /// # Errors
    /// When it cannot be made.
    pub fn new(scratch: &Utf8Path) -> io::Result<Self> {
        let folder = tempfile::Builder::new().prefix(whole::HALF).tempdir_in(scratch)?;
        let lock = File::open(folder.path())?;
        // Never waited for: who has it is a sweep, which is deleting it.
        lock.try_lock()?;
        Ok(Self { folder, _lock: lock })
    }

    /// Where it is.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    /// Takes the file or folder at `from` under `name`, a path in here with at most one folder above it; nothing when
    /// there is nothing. No link is followed. A folder is walked twice, so that what was sent or renamed during the first walk
    /// is there too: every file that kept its name throughout is in it, whole, as it was at the start or newer.
    ///
    /// # Errors
    /// When something cannot be read or linked.
    pub fn take(&self, from: &Utf8Path, name: &Utf8Path) -> io::Result<()> {
        self.watched(from, name, &mut |_| ())
    }

    /// The same, telling `each` the name of every file it took.
    fn watched(&self, from: &Utf8Path, name: &Utf8Path, each: &mut dyn FnMut(&Path)) -> io::Result<()> {
        let Some(found) = Self::there(from.symlink_metadata())? else { return Ok(()) };
        let to = self.folder.path().join(name);
        // Not all the way up: a sweep that beat the lock took this folder, and nothing may be missed for that.
        if let Some(above) = to.parent() {
            match std::fs::create_dir(above) {
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                made => made?,
            }
        }
        if !found.is_dir() {
            return std::fs::hard_link(from, to);
        }
        std::fs::create_dir(&to)?;
        let open = |path: &Path| Dir::open_ambient_dir(path, ambient_authority());
        let (from, to, aside) = (open(from.as_std_path())?, open(&to)?, open(self.folder.path())?);
        for _ in 0..2 {
            Self::walk(&from, &to, &aside, Path::new(""), each)?;
        }
        Ok(())
    }

    /// One walk of `from`, last name first: git's refs are then read before the objects they name, which are written
    /// before them. What is gone by the time it is asked for is left as an earlier walk had it.
    fn walk(from: &Dir, to: &Dir, aside: &Dir, path: &Path, each: &mut dyn FnMut(&Path)) -> io::Result<()> {
        let mut entries = from.entries()?.collect::<io::Result<Vec<_>>>()?;
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.file_name()));
        for entry in entries {
            let (name, path) = (entry.file_name(), path.join(entry.file_name()));
            let Some(kind) = Self::there(entry.what())? else { continue };
            if kind.is_dir() {
                let Some(inner) = Self::still(from, &name, true, from.open_dir(&name))? else { continue };
                match to.create_dir(&name) {
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                        // It was a file when it was walked before.
                        if !to.symlink_metadata(&name)?.is_dir() {
                            to.remove_file(&name)?;
                            to.create_dir(&name)?;
                        }
                    }
                    made => made?,
                }
                Self::walk(&inner, &to.open_dir(&name)?, aside, &path, each)?;
            } else if Self::still(from, &name, false, from.hard_link(&name, aside, Self::NEXT))?.is_some() {
                // Over what an earlier walk took; it was a folder then when this fails.
                if to.symlink_metadata(&name).is_ok_and(|there| there.is_dir()) {
                    to.remove_dir_all(&name)?;
                }
                aside.rename(Self::NEXT, to, &name)?;
                // A rename onto a second name of the same file does nothing.
                Self::there(aside.remove_file(Self::NEXT))?;
                each(&path);
            }
        }
        Ok(())
    }

    /// What came of using `name` as a folder, or not as one: `None` when it is gone, or is the other by now.
    fn still<T>(from: &Dir, name: &OsStr, folder: bool, used: io::Result<T>) -> io::Result<Option<T>> {
        match used {
            Err(_) if from.symlink_metadata(name).is_ok_and(|now| now.is_dir() != folder) => Ok(None),
            used => Self::there(used),
        }
    }

    /// What there is, `None` when it is gone.
    fn there<T>(found: io::Result<T>) -> io::Result<Option<T>> {
        match found {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            found => found.map(Some),
        }
    }

    /// Deletes it, and says when that fails.
    ///
    /// # Errors
    /// When not all of it can be deleted; a sweep does that then.
    pub fn close(self) -> io::Result<()> {
        self.folder.close()
    }
}
