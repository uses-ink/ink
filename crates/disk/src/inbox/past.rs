#[cfg(test)]
mod tests;

use std::io;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use exn::ResultExt;
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, UTIME_NOW, utimensat};

use super::older::Older;
use crate::error::Error;
use crate::whole;

/// The folder an [`Inbox`](super::Inbox) keeps its files of before in, under a name for each step on the way there: so
/// that whenever the machine stops, what is there says how to go on, and the writer's files are never the ones deleted.
#[derive(Debug)]
pub struct Past {
    at: Utf8PathBuf,
    /// What is on its way from one place to the other, where the system cannot swap two folders. It is not in that folder:
    /// it may be all there is of the writer's files.
    aside: Utf8PathBuf,
    /// Those of longer ago.
    pub(super) older: Older,
    /// Whether one came since they were trimmed.
    grown: AtomicBool,
}

impl Past {
    pub fn at(folder: &Utf8Path, aside: &Utf8Path) -> Self {
        let older = Older::at(folder.join("older"));
        Self { at: folder.to_owned(), aside: aside.to_owned(), older, grown: AtomicBool::new(true) }
    }

    /// The files as they were.
    fn kept(&self) -> Utf8PathBuf {
        self.at.join("kept")
    }

    /// A copy that is not whole yet.
    fn next(&self) -> Utf8PathBuf {
        self.at.join("next")
    }

    /// Ends what stopped halfway: a folder set aside goes to the place that is empty. When none is, no stop left it there, and
    /// nothing says that it is the older one: it stays where it is, for the host to look at.
    pub fn mend(&self, files: &Utf8Path) -> io::Result<()> {
        std::fs::create_dir_all(&self.at)?;
        self.older.mend()?;
        let aside = &self.aside;
        if aside.try_exists()? {
            let empty = [files.to_owned(), self.kept()].into_iter().find(|place| !place.exists());
            if let Some(place) = empty {
                std::fs::rename(aside, place)?;
            } else {
                tracing::error!(%aside, "this is left: the files and those of before are both in their places");
            }
        }
        // One was moved to the older ones, and nothing took its place yet.
        if !self.kept().try_exists()?
            && let Some(last) = self.older.all()?.first()
        {
            std::fs::rename(last, self.kept())?;
        }
        Self::gone(&self.next())
    }

    /// The files as they were before each of the last changes, the last one first.
    pub fn all(&self) -> io::Result<Vec<Utf8PathBuf>> {
        let kept = self.kept();
        let last = kept.try_exists()?.then_some(kept);
        Ok(last.into_iter().chain(self.older.all()?).collect())
    }

    /// Deletes the oldest until no more than `most` are left, and all but the last take no more than so many `bytes`.
    pub fn trim(&self, files: &Utf8Path, most: NonZeroUsize, bytes: u64) -> io::Result<()> {
        let kept = self.kept();
        if self.grown.swap(false, Ordering::Relaxed) && kept.try_exists()? {
            self.older.trim(&[files, &kept], most.get() - 1, bytes)?;
        }
        Ok(())
    }

    /// It, held open: it is the same folder wherever it is moved to.
    pub fn open(&self) -> io::Result<Dir> {
        Dir::open_ambient_dir(self.kept(), ambient_authority())
    }

    /// Puts it at `files`, and what was there in its place.
    pub fn swap(&self, files: &Utf8Path) -> exn::Result<(), Error> {
        let kept = self.kept();
        whole::swap(files, &kept, &self.aside)?;
        // What is kept now was the folder until now, whenever something came to it.
        let now = Timespec { tv_sec: 0, tv_nsec: UTIME_NOW };
        let times = Timestamps { last_access: now, last_modification: now };
        // They have changed places, which the date only tells of.
        if let Err(error) = utimensat(CWD, kept.as_std_path(), &times, AtFlags::empty()) {
            tracing::error!(%error, "a state of the folder has the date of an older one");
        }
        Ok(())
    }

    /// Waits until a swap is safe on the disk.
    pub fn settle(&self, files: &Utf8Path) -> io::Result<()> {
        whole::settle(files)?;
        whole::settle(&self.kept())
    }

    /// Keeps the files in `from` as the last ones. Those kept so far are older ones then.
    pub fn keep(&self, files: &Utf8Path, from: &Dir) -> exn::Result<(), Error> {
        self.copy(files, from)?;
        self.end().or_raise(|| Error::Write { path: files.to_owned() })
    }

    /// Another folder with the files in `from`, by links to them, which is kept once it [ends](Self::end).
    pub fn copy(&self, files: &Utf8Path, from: &Dir) -> exn::Result<Dir, Error> {
        let failed = || Error::Write { path: files.to_owned() };
        let whole = self.begin(files).or_raise(failed)?;
        // By name, not held open: there may be more folders than a process may have files open.
        let mut folders = vec![PathBuf::from(".")];
        let mut next = 0;
        while let Some(folder) = folders.get(next).cloned() {
            let (from, to) = (from.open_dir(&folder).or_raise(failed)?, whole.open_dir(&folder).or_raise(failed)?);
            for entry in from.entries().or_raise(failed)? {
                let entry = entry.or_raise(failed)?;
                let name = entry.file_name();
                if entry.file_type().or_raise(failed)?.is_dir() {
                    to.create_dir(&name).or_raise(failed)?;
                    folders.push(folder.join(name));
                } else {
                    from.hard_link(&name, &to, &name).or_raise(failed)?;
                }
            }
            next += 1;
        }
        // Once all are there: the first takes most of the others along, and each on its way would wait for the disk alone.
        for folder in folders {
            // As a file: the handle of a `Dir` is one the system does not sync.
            whole.open(folder).and_then(|folder| folder.sync_all()).or_raise(failed)?;
        }
        Ok(whole)
    }

    /// Takes back that the last ones were kept.
    pub fn forget(&self, files: &Utf8Path) -> io::Result<()> {
        Self::gone(&self.kept())?;
        self.mend(files)
    }

    /// An empty folder for another, which takes its place once it is whole.
    fn begin(&self, files: &Utf8Path) -> io::Result<Dir> {
        self.mend(files)?;
        let next = self.next();
        std::fs::create_dir(&next)?;
        Dir::open_ambient_dir(next, ambient_authority())
    }

    /// The one begun is whole: it is the last one now, and safe on the disk. What comes after it may be there sooner than what
    /// it replaced, on a file system that does not keep the order: after a power cut what was would be nowhere.
    pub fn end(&self) -> io::Result<()> {
        let kept = self.kept();
        if kept.try_exists()? {
            whole::settle(&self.older.add(&kept)?)?;
            self.grown.store(true, Ordering::Relaxed);
        }
        std::fs::rename(self.next(), &kept)?;
        whole::settle(&kept)
    }

    fn gone(folder: &Utf8Path) -> io::Result<()> {
        match std::fs::remove_dir_all(folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}
