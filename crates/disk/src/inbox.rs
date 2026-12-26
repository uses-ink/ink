mod build;
mod change;
mod contents;
mod draft;
mod due;
mod found;
mod history;
mod limits;
mod look;
mod may;
mod names;
mod older;
mod open;
mod over;
mod past;
mod places;
mod room;
#[cfg(test)]
mod tests;
mod twin;
mod undo;
mod untold;

use std::collections::BTreeSet;
use std::os::unix::fs::MetadataExt as _;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::fs::{Dir, MetadataExt as _};
use exn::ResultExt;
use model::Path;

use crate::error::Error;
use contents::Contents;
pub use draft::Draft;
use due::Due;
pub use found::Found;
pub use history::Step;
use may::May;
pub use may::Still;
use names::Names;
use past::Past;
pub use places::Places;
pub use room::{Held, Room};
use untold::Untold;

/// The folder of one writer, as uploads change it.
///
/// Nothing outside the folder is reached, whatever a path says. Nothing is taken that would bring it past
/// its [`Room`]; a folder already past it, because the room was made smaller, only shrinks. A file
/// shows up whole or not at all: it is a [`Draft`] elsewhere until it is kept. One `Inbox` at a time may be open on
/// a folder, since it counts what the folder holds.
#[derive(Debug)]
pub struct Inbox {
    tree: Arc<Tree>,
    may: May,
    untold: Untold,
}

/// What all who change a folder have of it together.
#[derive(Debug)]
pub struct Tree {
    places: Places,
    past: Past,
    /// Another one after an undo, which is done with `held` locked.
    files: RwLock<Dir>,
    drafts: Dir,
    /// The host may change it while the folder is open.
    room: Mutex<Room>,
    held: Mutex<Held>,
    /// The part of that which is still being sent. Taken with `held` locked.
    sent: Mutex<Held>,
    /// Bytes of the files whose places drafts that [wait](Draft::wait) will take. Changed with `held` locked.
    leaving: AtomicU64,
    /// Bytes of the largest file that was there when the folder was last counted.
    largest: AtomicU64,
    due: Due,
    names: Names,
    next: AtomicU64,
    /// Whether it takes nothing more. Set and read with `held` locked.
    shut: AtomicBool,
    /// Whether something was deleted since a build began to read it.
    lost: AtomicBool,
    /// The files a draft takes the place of, by disk and number: a rename does not free one for another draft.
    claimed: Mutex<BTreeSet<(u64, u64)>>,
}

impl Inbox {
    /// The most folders anything in one may be in: far more than a site has, and few enough to walk on any stack.
    pub const DEEPEST: usize = 32;

    /// The folder itself, as a writer names it: where it is on this machine is not for them.
    const ROOT: &str = "your folder";

    /// The names in a folder nobody has open that no writer can have given: only the host can move or delete those alone.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn odd(files: &Utf8Path) -> exn::Result<Vec<Utf8PathBuf>, Error> {
        Contents::of(files).map(|all| all.odd()).or_raise(|| Error::Read { path: files.to_owned() })
    }

    /// What it holds now, unfinished uploads counted.
    #[must_use]
    pub fn held(&self) -> Held {
        *self.lock()
    }

    /// Whether it is the folder at this path still, and takes changes: one deleted since is there no more, whatever was
    /// made in its place.
    #[must_use]
    pub fn stands(&self, files: &Utf8Path) -> bool {
        // An undo has the other folder there for a moment before it is this one's.
        let _held = self.lock();
        let there = std::fs::metadata(files).map(|there| (there.dev(), there.ino()));
        !self.shut.load(Ordering::Relaxed) && matches!((self.own(), there), (Some(own), Ok(there)) if own == there)
    }

    /// The disk and number of the folder it takes changes to: an undo puts another folder in its place, and one that
    /// is under way is waited for.
    #[must_use]
    pub fn id(&self) -> Option<(u64, u64)> {
        let _held = self.lock();
        self.own()
    }

    fn own(&self) -> Option<(u64, u64)> {
        self.files().dir_metadata().ok().map(|own| (own.dev(), own.ino()))
    }

    /// Starts a file that will be at `path` once it is kept.
    ///
    /// # Errors
    /// When there is no room for another file.
    pub fn draft(self: &Arc<Self>, path: &Path) -> exn::Result<Draft, Error> {
        Draft::new(self, path)
    }

    /// Takes nothing more, for good: once this is done, nothing in the folder changes by it.
    pub fn shut(&self) {
        let _held = self.lock();
        self.shut.store(true, Ordering::Relaxed);
    }

    /// Writes down that something at `path` is about to change, and keeps the folder as it is before the first change
    /// a build has not read. Only what can be done goes this far, or it would be kept for nothing.
    fn change(&self, path: &Path) -> exn::Result<(), Error> {
        self.open_still(path.as_str())?;
        if !self.due.raised() {
            let _hold = self.hold()?;
            self.keep()?;
            self.raise().or_raise(|| Error::Write { path: path.as_str().into() })?;
        }
        self.names.change(path);
        Ok(())
    }

    /// Counts what is in the folder now, whatever `held` says.
    fn count(&self) -> exn::Result<Held, Error> {
        Held::count(&self.files(), Self::ROOT.into())
    }

    /// Makes a build due. Where that is written down is for the host to know: a writer is told of what they changed.
    fn raise(&self) -> exn::Result<(), Error> {
        self.due.raise().or_raise(|| Error::Write { path: self.places.due.clone() })
    }

    fn files(&self) -> RwLockReadGuard<'_, Dir> {
        self.files.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn sent(&self) -> MutexGuard<'_, Held> {
        self.sent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The name of the next draft.
    fn name(&self) -> String {
        self.next.fetch_add(1, Ordering::Relaxed).to_string()
    }
}
