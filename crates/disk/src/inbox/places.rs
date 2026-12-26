use std::fs::File;
use std::os::unix::fs::MetadataExt as _;
use std::time::Duration;

use camino::{Utf8Path, Utf8PathBuf};
use exn::{ErrorExt as _, Exn};

use crate::error::Error;
use crate::lock::{Hold, Lock, Unheld};
use crate::whole;

/// Where an [`Inbox`](super::Inbox) keeps what it has. All but the last are folders on one file system, none inside
/// another. Without `drafts`, `before` and `due` nothing a writer sent is lost: what is on its way is never there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The writer's files. The folder they are in is locked by whoever moves or deletes them.
    pub files: Utf8PathBuf,
    /// The files while they change places with those of before, where the system cannot swap two folders.
    pub aside: Utf8PathBuf,
    /// Uploads not whole yet.
    pub drafts: Utf8PathBuf,
    /// What keeps the files as they were before the last changes.
    pub before: Utf8PathBuf,
    /// A file that is there while the folder holds a change no build has read.
    pub due: Utf8PathBuf,
    /// How long the right to move or delete the files is waited for.
    pub lock: Lock,
}

impl Places {
    /// The time a writer's folder is waited for, unless whoever names the places sets another.
    pub const WAIT: Lock = Lock::within(Duration::from_secs(10));

    /// Takes the right to move or delete the files, once whoever has it is done: so nobody meets them on their way from
    /// one of these places to another. One at a time has it, whichever program they are in. Blocks while it waits.
    ///
    /// # Errors
    /// When the folder they are in is not there or cannot be locked, or somebody keeps it.
    pub fn hold(&self) -> Result<Hold, Unheld> {
        let path = whole::folder(&self.files);
        loop {
            let folder = File::open(path)?;
            let opened = folder.metadata()?.ino();
            let hold = self.lock.alone(folder)?;
            // Whoever had it may have taken it away while this waited, and another may be at its name by now.
            if opened == std::fs::metadata(path)?.ino() {
                return Ok(hold);
            }
        }
    }

    /// What to say of a [hold](Self::hold) that did not come about while `path` was changed.
    pub(super) fn unheld(&self, unheld: Unheld, path: Utf8PathBuf) -> Exn<Error> {
        match unheld {
            Unheld::Taken => {
                // The folder has the writer's handle in it.
                tracing::warn!(folder = %self.files, "something else keeps this writer's files, and they are left as they are");
                Error::Changing.raise()
            }
            Unheld::Failed(error) => error.raise().raise(Error::Write { path }),
        }
    }

    /// All of them under one folder.
    #[must_use]
    pub fn under(root: &Utf8Path) -> Self {
        let [files, aside, drafts, before, due] =
            ["files", "aside", "drafts", "before", "due"].map(|name| root.join(name));
        Self { files, aside, drafts, before, due, lock: Self::WAIT }
    }
}
