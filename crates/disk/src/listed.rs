use std::io::{self, ErrorKind};

use cap_std::fs::{DirEntry, FileType};

/// What an entry of a folder is, on any file system. A list of names need not say it, as on jfs or some that come over a
/// network, and then the entry itself is asked, as `std` does by itself.
pub trait Listed {
    /// What it is; a link is one. What is gone meanwhile may be nothing that is known.
    fn what(&self) -> io::Result<FileType>;
}

impl Listed for DirEntry {
    #[expect(clippy::disallowed_methods, reason = "this is where the entry is asked when it does not say")]
    fn what(&self) -> io::Result<FileType> {
        let said = self.file_type()?;
        if said.is_file() || said.is_dir() || said.is_symlink() {
            return Ok(said);
        }
        match self.metadata() {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(said),
            found => found.map(|found| found.file_type()),
        }
    }
}
