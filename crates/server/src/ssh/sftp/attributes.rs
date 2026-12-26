use std::time::{Duration, SystemTime, UNIX_EPOCH};

use disk::Found;
use russh_sftp::protocol::{FileAttributes, FileMode};

/// What sftp says about a file: its size, and rights that fit a folder with one owner.
pub struct Attributes;

impl Attributes {
    pub fn of(found: &Found) -> FileAttributes {
        let (kind, rights) = if found.folder { (FileMode::DIR, 0o755) } else { (FileMode::REG, 0o644) };
        let changed = found.changed.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
        let changed = changed.and_then(|since| u32::try_from(since.as_secs()).ok());
        FileAttributes {
            size: Some(found.bytes),
            permissions: Some(kind.bits() | rights),
            atime: changed,
            mtime: changed,
            ..FileAttributes::empty()
        }
    }

    /// When a client says something last changed.
    pub fn changed(said: &FileAttributes) -> Option<SystemTime> {
        said.mtime.map(|since| UNIX_EPOCH + Duration::from_secs(since.into()))
    }
}
