use std::io::{ErrorKind, Result};
use std::num::NonZeroUsize;

use camino::Utf8Path;
use cap_std::ambient_authority;
use cap_std::fs::Dir;
use exn::ResultExt;
use model::Size;

use crate::error::Error;
use crate::listed::Listed as _;

/// The most a writer's folder may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    /// Files and folders, together.
    pub files: usize,
    /// Bytes of one file.
    pub file_bytes: u64,
    /// Bytes of all files.
    pub total_bytes: u64,
    /// Changes to the folder that can be undone. What only the older ones hold takes at most as much as the folder may.
    pub changes: NonZeroUsize,
    /// Bytes of the disk that stay free, whoever sends: a site is built beside the one it replaces.
    pub spare: u64,
}

/// What a writer's folder holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Held {
    /// Files and folders, together.
    pub files: usize,
    /// Bytes of all files.
    pub bytes: u64,
}

impl Held {
    /// Counts what is in a folder nobody has open as an [`Inbox`](super::Inbox).
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn of(folder: &Utf8Path) -> exn::Result<Self, Error> {
        let dir = Dir::open_ambient_dir(folder, ambient_authority());
        Self::count(&dir.or_raise(|| Error::Read { path: folder.to_owned() })?, folder)
    }

    /// Counts what is in a folder, which is at `place`.
    pub(super) fn count(dir: &Dir, place: &Utf8Path) -> exn::Result<Self, Error> {
        Self::sized(dir, place).map(|(held, _)| held)
    }

    /// [`count`](Self::count), with the bytes of the largest file.
    pub(super) fn sized(dir: &Dir, place: &Utf8Path) -> exn::Result<(Self, u64), Error> {
        let read = || Error::Read { path: place.to_owned() };
        let (mut held, mut largest) = (Self::default(), 0);
        let mut left = vec![dir.try_clone().or_raise(read)?];
        while let Some(dir) = left.pop() {
            for entry in Self::still(dir.entries()).or_raise(read)?.into_iter().flatten() {
                let Some(entry) = Self::still(entry).or_raise(read)? else { continue };
                if entry.what().or_raise(read)?.is_dir() {
                    let Some(inside) = Self::still(entry.open_dir()).or_raise(read)? else { continue };
                    left.push(inside);
                } else {
                    let Some(meta) = Self::still(entry.metadata()).or_raise(read)? else { continue };
                    held.bytes += meta.len();
                    largest = largest.max(meta.len());
                }
                held.files += 1;
            }
        }
        Ok((held, largest))
    }

    /// Nothing when it went since it was listed, as it may in a folder its writer sends to meanwhile.
    fn still<T>(found: Result<T>) -> Result<Option<T>> {
        match found {
            Err(gone) if gone.kind() == ErrorKind::NotFound => Ok(None),
            found => found.map(Some),
        }
    }

    /// Whether this is more than a folder with `room` may hold.
    #[must_use]
    pub fn past(&self, room: Room) -> bool {
        self.files > room.files || self.bytes > room.total_bytes
    }

    /// Whether so many more files and bytes still fit.
    pub(super) fn admit(&self, room: Room, files: usize, bytes: u64) -> exn::Result<(), Error> {
        // What is not added is not refused: a folder past its room still takes what makes nothing of it larger.
        if files > 0 && self.files.saturating_add(files) > room.files {
            exn::bail!(Error::Many { limit: room.files });
        }
        if bytes > 0 && self.bytes.saturating_add(bytes) > room.total_bytes {
            exn::bail!(Error::Full { limit: Size(room.total_bytes) });
        }
        Ok(())
    }

    /// Counts one file or folder less, which had so many bytes.
    pub(super) fn release(&mut self, bytes: u64) {
        self.files = self.files.saturating_sub(1);
        self.bytes = self.bytes.saturating_sub(bytes);
    }
}
