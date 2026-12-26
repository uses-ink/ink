use std::io;
use std::time::SystemTime;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;
use model::Change;

use super::Inbox;
use super::contents::Contents;
use super::past::Past;
use crate::error::Error;

/// One change to a folder: all that came between two builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// When it began.
    pub at: SystemTime,
    /// What it did.
    pub changes: Vec<(Change, Utf8PathBuf)>,
}

impl Inbox {
    /// The changes that can be undone, the last one first.
    ///
    /// # Errors
    /// When they cannot be read.
    pub fn history(&self) -> exn::Result<Vec<Step>, Error> {
        let _held = self.lock();
        self.steps()
    }

    /// The same, for one who holds the lock.
    pub(super) fn steps(&self) -> exn::Result<Vec<Step>, Error> {
        let read = || Error::Read { path: Self::ROOT.into() };
        let mut after = Contents::of(&self.places.files).or_raise(read)?;
        let mut steps = Vec::new();
        for folder in self.past.all().or_raise(read)? {
            let at = std::fs::metadata(&folder).and_then(|folder| folder.modified()).or_raise(read)?;
            let before = Contents::of(&folder).or_raise(read)?;
            steps.push(Step { at, changes: after.since(&before) });
            after = before;
        }
        Ok(steps)
    }

    /// Whether the last change came to an empty folder, so that one undo empties it again.
    #[must_use]
    pub fn first(&self) -> bool {
        let _held = self.lock();
        let before = self.past.all().ok().and_then(|all| all.into_iter().next());
        before.and_then(|folder| std::fs::read_dir(folder).ok()).is_some_and(|mut held| held.next().is_none())
    }
}

impl Past {
    /// Forgets the states that are the folder as it is now, to the last file: to go back to one would change nothing. A
    /// stop before a change leaves one, and so does an undo of several steps. It gives what the folder holds.
    pub fn tidy(&self, files: &Utf8Path) -> io::Result<Contents> {
        let now = Contents::of(files)?;
        for folder in self.all()? {
            if Contents::of(&folder)? == now {
                self.older.discard(&folder)?;
            }
        }
        self.mend(files)?;
        Ok(now)
    }
}
