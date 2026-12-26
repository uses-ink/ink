use std::sync::atomic::Ordering;

use camino::Utf8Path;
use exn::ResultExt;

use super::Inbox;
use super::due::Due;
use crate::error::Error;

/// What a build and the folder it reads tell each other.
impl Inbox {
    /// A build reads the folder from now on: what changes after this is for the next one. It says whether something
    /// was deleted since the build before.
    #[must_use]
    pub fn begin(&self) -> bool {
        let _held = self.lock();
        self.due.read();
        self.lost.swap(false, Ordering::Relaxed)
    }

    /// The build that began last came to nothing, so what it was told is for the next one.
    pub fn unbuilt(&self, lost: bool) {
        self.lost.fetch_or(lost, Ordering::Relaxed);
    }

    /// The same of a site that is safe on the disk: it stands, and may be shown as soon as a server starts, though the
    /// folder is due.
    ///
    /// # Errors
    /// When that cannot be written down; the next server then shows nothing of it before a build.
    pub fn stand(&self) -> exn::Result<(), Error> {
        let _held = self.lock();
        self.due.stand().or_raise(|| Error::Write { path: self.places.due.clone() })
    }

    /// Whether the mark at `due`, of a folder that is due, says that its site [stands](Self::stand).
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn stood(due: &Utf8Path) -> exn::Result<bool, Error> {
        Due::stood(due).or_raise(|| Error::Read { path: due.to_owned() })
    }

    /// Whether something changed since a build began to read it.
    #[must_use]
    pub fn changed(&self) -> bool {
        let _held = self.lock();
        self.due.raised()
    }

    /// Whether it holds a change that no build has put on the site.
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn due(&self) -> exn::Result<bool, Error> {
        self.due.there().or_raise(|| Error::Read { path: self.places.due.clone() })
    }

    /// The build that began last is done, and none is due unless something changed since. It says so once what the
    /// build read is safe on the disk, and not at all if that failed. One that is [shut](Self::shut) cannot
    /// tell: another may be in its place, and hold what no build has read.
    ///
    /// # Errors
    /// When that cannot be written down; at worst the folder is then built once more.
    pub fn built(&self) -> exn::Result<(), Error> {
        // A change that comes meanwhile makes the folder due by itself.
        self.settle()?;
        let _held = self.lock();
        if self.shut.load(Ordering::Relaxed) {
            return Ok(());
        }
        self.due.clear().or_raise(|| Error::Write { path: self.places.due.clone() })?;
        let _hold = self.hold()?;
        let trimmed = self.past.trim(&self.places.files, self.room().changes, self.room().total_bytes);
        trimmed.or_raise(|| Error::Write { path: self.places.before.clone() })
    }

    /// Waits until the names of all that was changed so far are on the disk: nobody is told that a change is done before.
    ///
    /// # Errors
    /// When that is not known. What was changed is there all the same.
    pub fn settle(&self) -> exn::Result<(), Error> {
        let _turn = self.names.turn();
        let held = self.lock();
        let files = self.files().try_clone().or_raise(|| Error::Read { path: Self::ROOT.into() })?;
        let folders = self.names.take();
        // What changes from here on need not wait for the disk.
        drop(held);
        self.names.settle(folders, &files).or_raise(|| Error::Write { path: Self::ROOT.into() })
    }
}
