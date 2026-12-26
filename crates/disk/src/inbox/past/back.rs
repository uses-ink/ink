//! An undo, in steps of which each says by the names it leaves how to go on after a stop: what it goes back to is at `back`,
//! changes places with the files, and what the files were goes from there to the states before.

use std::io;

use camino::{Utf8Path, Utf8PathBuf};
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, UTIME_NOW, utimensat};

use super::Past;
use crate::error::Error;
use crate::inbox::contents::Contents;
use crate::whole;

impl Past {
    /// What an undo goes back to, and then what the files were.
    fn back(&self) -> Utf8PathBuf {
        self.at.join("back")
    }

    /// Takes the state before the last change out of the history, to go back to it.
    pub fn take(&self) -> io::Result<()> {
        std::fs::rename(self.kept(), self.back())
    }

    /// Takes the copy that was made of an older state, to go back to it; that one stays in the history.
    pub fn ready(&self) -> io::Result<()> {
        std::fs::rename(self.next(), self.back())?;
        whole::settle(&self.back())
    }

    /// Puts what was taken at `files`, and what was there in its place.
    pub fn swap(&self, files: &Utf8Path) -> exn::Result<(), Error> {
        whole::swap(files, &self.back(), &self.aside)
    }

    /// Puts what the files were on top of the history; all of it is safe on the disk then.
    pub fn over(&self, files: &Utf8Path) -> io::Result<()> {
        let back = self.back();
        // It was the folder until now, whenever something came to it.
        let now = Timespec { tv_sec: 0, tv_nsec: UTIME_NOW };
        let times = Timestamps { last_access: now, last_modification: now };
        if let Err(error) = utimensat(CWD, back.as_std_path(), &times, AtFlags::empty()) {
            tracing::error!(%error, "a state of the folder has the date of an older one");
        }
        // Before it is anywhere but at `back`, which alone says that an undo was on its way.
        whole::settle(files)?;
        self.top(&back)
    }

    /// Ends an undo that a stop cut off. Where the files are not there, they did not change places yet.
    pub(super) fn turn(&self, files: &Utf8Path) -> io::Result<()> {
        let (aside, back) = (&self.aside, self.back());
        if aside.try_exists()? {
            let empty = [files, &back].into_iter().find(|place| !place.exists());
            if let Some(place) = empty {
                std::fs::rename(aside, place)?;
            } else {
                tracing::error!(%aside, "this is left: the files and what an undo goes back to are both in their places");
            }
        }
        if !back.try_exists()? {
            return Ok(());
        }
        if self.kept().try_exists()? {
            let held = Contents::of(&back)?;
            for state in self.all()? {
                // The copy of it that was to be gone back to: none was the folder when that was made.
                if Contents::of(&state)? == held {
                    return self.older.discard(&back);
                }
            }
        }
        self.top(&back)
    }
}
