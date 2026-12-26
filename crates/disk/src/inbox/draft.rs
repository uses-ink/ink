mod keep;
mod sync;
mod wait;

use std::fs::File;
use std::io::Seek as _;
use std::os::unix::fs::FileExt as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use exn::ResultExt;
use model::{Path, Place, Size};

use super::over::Over;
use super::{Found, Held, Inbox};
use crate::error::Error;

/// The files refused for a full disk since [`Draft::turned_away`] was last asked, whichever folder they were for.
static TURNED_AWAY: AtomicU64 = AtomicU64::new(0);

/// A file being uploaded. It takes its place in the folder when it is kept; dropped before that, it never was.
#[derive(Debug)]
pub struct Draft {
    pub(super) inbox: Arc<Inbox>,
    pub(super) file: File,
    /// Its name among the drafts; `None` once it is kept.
    name: Option<String>,
    pub(super) path: Path,
    pub(super) bytes: u64,
    /// The file it takes the place of, so that the folder does not grow by it.
    pub(super) over: Option<Over>,
    /// How many of the inbox's leaving bytes are its own.
    leaving: u64,
}

impl Draft {
    /// How many files the full disk refused since this was last asked: for one line in the log about all of them.
    #[must_use]
    pub fn turned_away() -> u64 {
        TURNED_AWAY.swap(0, Ordering::Relaxed)
    }

    pub(super) fn new(inbox: &Arc<Inbox>, path: &Path) -> exn::Result<Self, Error> {
        let mut held = inbox.lock();
        inbox.open_still(path.as_str())?;
        Inbox::shallow(path, 0)?;
        let there = inbox.find(&Place::At(path.clone())).ok();
        let there = there.filter(|there| !there.folder);
        let over = there.and_then(|there| Over::claim(inbox, path, there.bytes));
        let admitted = held.admit(inbox.room(), usize::from(over.is_none()), 0);
        // With no place of its own it needs one more, which it would not if it had the file's.
        admitted.map_err(|full| Over::refused(inbox, path, over.is_none(), *held, (0, 0), full))?;
        let name = inbox.name();
        let options = cap_std::fs::OpenOptions::new().read(true).write(true).create_new(true).clone();
        let file = inbox.drafts.open_with(&name, &options).map_err(|error| Inbox::unwritten(path, error))?;
        held.files += 1;
        inbox.sent().files += 1;
        drop(held);
        Ok(Self {
            inbox: Arc::clone(inbox),
            file: file.into_std(),
            name: Some(name),
            path: path.clone(),
            bytes: 0,
            over,
            leaving: 0,
        })
    }

    /// Makes it what is at its path now, for a change to a part of that.
    ///
    /// # Errors
    /// When there is no file there, or no room for another copy of it.
    pub fn load(&mut self) -> exn::Result<(), Error> {
        let mut from = self.inbox.read(&self.path)?;
        self.resize(0)?;
        self.file.rewind().or_raise(|| self.failed())?;
        self.grow(from.metadata().or_raise(|| self.failed())?.len())?;
        std::io::copy(&mut from, &mut self.file).or_raise(|| self.failed())?;
        Ok(())
    }

    /// Where it will be.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The same file to read, which shows what is written to it from now on too.
    ///
    /// # Errors
    /// When the system does not give another.
    pub fn reader(&self) -> exn::Result<File, Error> {
        self.file.try_clone().or_raise(|| Error::Read { path: self.path.as_str().into() })
    }

    /// What it is so far.
    #[must_use]
    pub fn found(&self) -> Found {
        let changed = self.file.metadata().and_then(|file| file.modified()).ok();
        Found { folder: false, bytes: self.bytes, changed }
    }

    /// Writes `bytes` at `offset`.
    ///
    /// # Errors
    /// When the file or the folder would hold more than it may.
    pub fn write(&mut self, offset: u64, bytes: &[u8]) -> exn::Result<(), Error> {
        // As on any disk, nothing written far on makes nothing longer.
        if bytes.is_empty() {
            return Ok(());
        }
        self.grow(offset.saturating_add(bytes.len() as u64))?;
        self.file.write_all_at(bytes, offset).or_raise(|| self.failed())
    }

    /// Reads into `bytes` from `offset`, and says how many there were.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn read(&self, offset: u64, bytes: &mut [u8]) -> exn::Result<usize, Error> {
        self.file.read_at(bytes, offset).or_raise(|| self.failed())
    }

    /// Makes it `bytes` long: cut, or filled up with zeros.
    ///
    /// # Errors
    /// When the file or the folder would hold more than it may.
    pub fn resize(&mut self, bytes: u64) -> exn::Result<(), Error> {
        self.grow(bytes)?;
        self.file.set_len(bytes).or_raise(|| self.failed())?;
        let mut held = self.inbox.lock();
        held.bytes = held.bytes.saturating_sub(self.bytes - bytes);
        self.inbox.sent().bytes -= self.bytes - bytes;
        drop(held);
        self.bytes = bytes;
        Ok(())
    }

    /// Says when it last changed, for a client that goes by that to see what is new.
    ///
    /// # Errors
    /// When the system does not take it.
    pub fn date(&self, changed: SystemTime) -> exn::Result<(), Error> {
        self.file.set_modified(changed).or_raise(|| self.failed())
    }

    /// Takes room for the file to be `bytes` long, when that is longer than it is.
    fn grow(&mut self, bytes: u64) -> exn::Result<(), Error> {
        let room = self.inbox.room();
        // One that is no longer than the file it replaces is taken, however small the limit of one file is by now.
        if bytes > room.file_bytes && self.over.as_ref().is_none_or(|over| bytes > over.bytes) {
            exn::bail!(Error::Big { path: self.path.as_str().into(), limit: Size(room.file_bytes) });
        }
        let more = bytes.saturating_sub(self.bytes);
        if more > self.inbox.left()? {
            TURNED_AWAY.fetch_add(1, Ordering::Relaxed);
            exn::bail!(Error::Short);
        }
        let mut held = self.inbox.lock();
        let replaced = self.over.as_ref().map_or(0, |over| over.bytes);
        // What it takes the place of goes when it is kept, so what has to fit is the folder without that.
        if self.over.is_none() || self.bytes.saturating_add(more) > replaced {
            let leaving = self.inbox.leaving.load(Ordering::Relaxed);
            let after = Held { bytes: held.bytes.saturating_sub(replaced.saturating_add(leaving)), ..*held };
            let admitted = after.admit(room, 0, more);
            admitted.map_err(|full| {
                let staying = Held { bytes: held.bytes.saturating_sub(leaving), ..*held };
                Over::refused(&self.inbox, &self.path, self.over.is_none(), staying, (self.bytes + more, more), full)
            })?;
        }
        held.bytes += more;
        self.inbox.sent().bytes += more;
        drop(held);
        self.bytes += more;
        Ok(())
    }

    pub(super) fn failed(&self) -> Error {
        Error::Write { path: self.path.as_str().into() }
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        let inbox = Arc::clone(&self.inbox);
        let held = inbox.lock();
        self.done_waiting();
        drop(held);
        if let Some(name) = self.name.take() {
            // One that cannot be deleted now goes when the inbox is next opened, and takes room until then.
            if self.inbox.drafts.remove_file(name).is_ok() {
                let mut held = self.inbox.lock();
                held.release(self.bytes);
                self.inbox.sent().release(self.bytes);
            }
        }
    }
}
