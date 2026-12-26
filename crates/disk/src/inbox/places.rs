use std::fs::File;
use std::io;
use std::os::unix::fs::MetadataExt as _;

use camino::{Utf8Path, Utf8PathBuf};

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
}

/// The right to move or delete a writer's files, for one at a time, whichever program they are in.
#[derive(Debug)]
pub struct Hold(#[expect(dead_code, reason = "held for its lock")] File);

impl Places {
    /// Takes the right to move or delete the files, once whoever has it is done: so nobody meets them on their way from
    /// one of these places to another.
    ///
    /// # Errors
    /// When the folder they are in is not there, or cannot be locked.
    pub fn hold(&self) -> io::Result<Hold> {
        let path = whole::folder(&self.files);
        loop {
            let folder = File::open(path)?;
            folder.lock()?;
            // Whoever had it may have taken it away while this waited, and another may be at its name by now.
            if folder.metadata()?.ino() == std::fs::metadata(path)?.ino() {
                return Ok(Hold(folder));
            }
        }
    }

    /// All of them under one folder.
    #[must_use]
    pub fn under(root: &Utf8Path) -> Self {
        let [files, aside, drafts, before, due] =
            ["files", "aside", "drafts", "before", "due"].map(|name| root.join(name));
        Self { files, aside, drafts, before, due }
    }
}
