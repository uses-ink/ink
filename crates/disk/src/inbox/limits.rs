use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use exn::ResultExt;
use model::{Path, Place};

use super::{Inbox, Room};
use crate::error::Error;

/// The room of a folder, and what it comes to for those who read it or send to it.
impl Inbox {
    /// The most it may hold.
    #[must_use]
    pub fn room(&self) -> Room {
        *self.room.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives it another room from now on.
    pub fn allow(&self, room: Room) {
        *self.room.lock().unwrap_or_else(PoisonError::into_inner) = room;
    }

    /// The room that what reads the folder goes by: what is in it already stays on the site, when its room was made
    /// smaller than that. Only the inbox itself refuses growth.
    #[must_use]
    pub fn most(&self) -> Room {
        let (room, held) = (self.room(), self.held());
        Room {
            files: room.files.max(held.files),
            file_bytes: room.file_bytes.max(self.largest.load(Ordering::Relaxed)),
            total_bytes: room.total_bytes.max(held.bytes),
            ..room
        }
    }

    /// The most bytes a file sent to `path` may have: the limit, or what is there when that is longer.
    #[must_use]
    pub fn longest(&self, path: &Path) -> u64 {
        let there = self.find(&Place::At(path.clone())).ok().filter(|there| !there.folder);
        there.map_or(0, |there| there.bytes).max(self.room().file_bytes)
    }

    /// How many bytes more the disk takes from anyone.
    ///
    /// # Errors
    /// When the system does not say.
    pub fn left(&self) -> exn::Result<u64, Error> {
        let disk = rustix::fs::fstatvfs(&self.drafts).or_raise(|| Error::Read { path: Self::ROOT.into() })?;
        Ok(disk.f_bavail.saturating_mul(disk.f_frsize).saturating_sub(self.room().spare))
    }
}
