#[cfg(test)]
mod tests;

use std::ffi::{CStr, CString};
use std::io::{ErrorKind, Result};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use camino::Utf8Path;
use rustix::fs::{
    AtFlags, CWD, Dir, FileType, Mode, OFlags, chmodat, fchmod, fstat, openat, renameat, statat, unlinkat,
};
use rustix::io::Errno;

use crate::Inbox;

/// Deletes a folder and all in it, whatever a build that was taken over made of it: folders nested deeper than a stack or
/// the open files of a process reach, or folders that nobody may open. Whoever calls it keeps all others away meanwhile, or
/// one would miss what the other lifted.
///
/// # Errors
/// When it is not there, or something in it cannot be deleted; the rest is deleted all the same.
pub fn raze(folder: &Utf8Path) -> Result<()> {
    // A link goes, and what it leads to stays.
    if !folder.symlink_metadata()?.is_dir() {
        return std::fs::remove_file(folder);
    }
    let cleared = clear(folder, None);
    // What could not be opened may be empty.
    std::fs::remove_dir(folder).or_else(|error| cleared.and(Err(error)))
}

/// Deletes all that is in a folder, but for a file with the name `kept`; one that is no plain file goes too. Whoever calls
/// it keeps all others away, as for [`raze`].
///
/// # Errors
/// As for [`raze`].
pub(crate) fn clear(folder: &Utf8Path, kept: Option<&str>) -> Result<()> {
    let top = open(CWD, &CString::new(folder.as_str())?)?;
    let mut raze = Raze { top: top.as_fd(), name: 0, lifted: Vec::new() };
    let cleared = raze.all(kept);
    // By now there may be room for the names of the folders that lay deep.
    match &cleared {
        Err(error) if matches!(error.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded) => raze.all(kept),
        _ => cleared,
    }
}

/// A folder as it is emptied.
struct Raze<'top> {
    top: BorrowedFd<'top>,
    /// The next name to lift a folder to.
    name: u64,
    /// The names of those that were lifted, and are not deleted yet.
    lifted: Vec<CString>,
}

impl Raze<'_> {
    /// How many folders deep it goes: as deep as ink makes any. What is in one deeper is lifted to the top first, which needs
    /// room for a name there, so that is only done to what a build that was taken over made.
    const DEEP: usize = Inbox::DEEPEST;

    fn all(&mut self, kept: Option<&str>) -> Result<()> {
        let mut done = self.empty(self.top, 0, kept);
        while let Some(name) = self.lifted.pop() {
            done = done.and(self.fell(self.top, &name, 1));
        }
        done
    }

    /// Deletes what is in the folder `at`, which is so many deep.
    fn empty(&mut self, at: BorrowedFd<'_>, deep: usize, kept: Option<&str>) -> Result<()> {
        let mut done = Ok(());
        for entry in Dir::read_from(at)? {
            let entry = entry?;
            let name = entry.file_name();
            if matches!(name.to_bytes(), b"." | b"..") {
                continue;
            }
            let kind = match entry.file_type() {
                // Some file systems do not say it here.
                FileType::Unknown => match statat(at, name, AtFlags::SYMLINK_NOFOLLOW) {
                    Err(Errno::NOENT) => continue,
                    known => FileType::from_raw_mode(known?.st_mode),
                },
                kind => kind,
            };
            if kind == FileType::RegularFile && kept.is_some_and(|kept| name.to_bytes() == kept.as_bytes()) {
                continue;
            }
            let gone = if kind == FileType::Directory {
                self.fell(at, name, deep + 1)
            } else {
                absent(unlinkat(at, name, AtFlags::empty()))
            };
            done = done.and(gone);
        }
        done
    }

    /// Deletes a folder that is `deep` by now, or lifts it.
    fn fell(&mut self, at: BorrowedFd<'_>, name: &CStr, deep: usize) -> Result<()> {
        let emptied = match open(at, name) {
            // Only who may write to a folder may move it, so it is opened for that too.
            Ok(_) if deep > Self::DEEP => return self.lift(at, name),
            Ok(folder) => self.empty(folder.as_fd(), deep, None),
            Err(error) => Err(error),
        };
        // One of somebody else that is empty goes though it cannot be opened.
        absent(unlinkat(at, name, AtFlags::REMOVEDIR)).or_else(|error| emptied.and(Err(error)))
    }

    /// Moves a folder to the next name at the top that is free.
    fn lift(&mut self, at: BorrowedFd<'_>, name: &CStr) -> Result<()> {
        loop {
            let to = CString::new(self.name.to_string())?;
            self.name += 1;
            match renameat(at, name, self.top, &to) {
                Err(Errno::EXIST | Errno::NOTEMPTY | Errno::NOTDIR) => {}
                moved => {
                    moved?;
                    self.lifted.push(to);
                    return Ok(());
                }
            }
        }
    }
}

/// Opens a folder, and lets its owner in first where that must be.
fn open(at: BorrowedFd<'_>, name: &CStr) -> Result<OwnedFd> {
    let all = Mode::RWXU;
    let open = || openat(at, name, OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC, Mode::empty());
    let folder = match open() {
        Err(Errno::ACCESS) => {
            chmodat(at, name, all, AtFlags::empty())?;
            open()?
        }
        folder => folder?,
    };
    if !Mode::from_raw_mode(fstat(&folder)?.st_mode).contains(all) {
        match fchmod(&folder, all) {
            // It is somebody else's: the delete says whether that matters.
            Err(Errno::PERM) => {}
            changed => changed?,
        }
    }
    Ok(folder)
}

/// What was to be deleted is not there: one that was lifted may be met twice.
fn absent(gone: rustix::io::Result<()>) -> Result<()> {
    match gone {
        Err(Errno::NOENT) => Ok(()),
        gone => Ok(gone?),
    }
}
