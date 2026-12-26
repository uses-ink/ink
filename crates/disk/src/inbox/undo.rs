use std::num::NonZeroUsize;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use exn::ResultExt;

use super::Inbox;
use super::contents::Contents;
use super::history::Step;
use super::names::Names;
use super::places::Places;
use super::room::Held;
use crate::error::Error;
use crate::lock::Hold;

/// The folder as it was before the last changes, all that came between two builds. It is a folder of links to the same
/// files, which costs no room as long as they are there: a file is never changed in place, only replaced.
impl Inbox {
    /// Puts the folder back to what it was so many changes ago, and keeps what it was until now as the one before, so that
    /// to go one step back after that takes it back. `false` when there were not as many changes.
    ///
    /// # Errors
    /// When that is what it holds already, or either cannot be read or moved; the folder is then one or the other, whole.
    pub fn undo(&self, steps: NonZeroUsize) -> exn::Result<bool, Error> {
        self.back(&mut self.lock(), steps)
    }

    /// Once the last `steps` changes were undone: how many an undo takes to go one change further back than that,
    /// when so many are kept.
    ///
    /// # Errors
    /// As [`Self::history`].
    pub fn further(&self, steps: NonZeroUsize) -> exn::Result<Option<NonZeroUsize>, Error> {
        // What was there before the undo is the last one kept now, on top of those still older than what it went back to.
        let further = steps.saturating_add(1);
        Ok((self.history()?.len() >= further.get()).then_some(further))
    }

    /// The same for all of these changes, as [`Self::history`] told them; `false` when they are not the last ones any more.
    ///
    /// # Errors
    /// As [`Self::undo`], and when it cannot be read when they were.
    pub fn revert(&self, shown: &[Step]) -> exn::Result<bool, Error> {
        let mut held = self.lock();
        let Some(steps) = NonZeroUsize::new(shown.len()) else { return Ok(false) };
        if self.steps()?.starts_with(shown) { self.back(&mut held, steps) } else { Ok(false) }
    }

    /// The right to move the files, if they are there still: the host may have deleted them from another program.
    pub(super) fn hold(&self) -> exn::Result<Hold, Error> {
        let Places { files, aside, .. } = &self.places;
        let hold = self.places.hold();
        if ![files, aside].into_iter().any(|place| place.exists()) {
            exn::bail!(Error::Shut { path: Self::ROOT.into() });
        }
        hold.map_err(|unheld| self.places.unheld(unheld, Self::ROOT.into()))
    }

    fn back(&self, held: &mut Held, steps: NonZeroUsize) -> exn::Result<bool, Error> {
        self.open_still(Self::ROOT)?;
        let _hold = self.hold()?;
        let places = &self.places;
        let failed = || Error::Write { path: Self::ROOT.into() };
        self.past.mend(&places.files).or_raise(failed)?;
        let all = self.past.all().or_raise(failed)?;
        let Some(back) = all.get(steps.get() - 1) else { return Ok(false) };
        if Contents::same(&places.files, back).or_raise(failed)? {
            exn::bail!(Error::Same { path: Self::ROOT.into() });
        }
        let further = steps > NonZeroUsize::MIN;
        // All that can fail comes before the swap, but to wait for the disk.
        let old = self.count()?;
        let files = if further {
            // Held open: it may be moved when those that are the folder as it is go. With one of them there a stop could not
            // tell whether what is to be gone back to, or the folder until now, is the copy of another.
            let back = Dir::open_ambient_dir(back, ambient_authority()).or_raise(failed)?;
            self.past.tidy(&places.files).or_raise(failed)?;
            self.past.copy(&places.files, &back)?
        } else {
            self.past.open().or_raise(failed)?
        };
        let (new, largest) = Held::sized(&files, Self::ROOT.into())?;
        self.largest.fetch_max(largest, Ordering::Relaxed);
        let folders = Names::within(&files).or_raise(failed)?;
        self.raise().or_raise(failed)?;
        let turned = if further { self.past.ready() } else { self.past.take() };
        if let Err(error) = turned.or_raise(failed).and_then(|()| self.past.swap(&places.files)) {
            // The folder is as it was, or as it is to be, and the history is right for either.
            self.past.mend(&places.files).or_raise(failed)?;
            return Err(error.raise(failed()));
        }
        // What is still being sent is counted too, and stays.
        held.files = held.files.saturating_sub(old.files) + new.files;
        held.bytes = held.bytes.saturating_sub(old.bytes) + new.bytes;
        *self.files.write().unwrap_or_else(PoisonError::into_inner) = files;
        self.names.renew(folders);
        // The folder is the other one by now, so this is no failure of the undo: it is built like any, and the next change
        // ends what is left to do.
        if let Err(error) = self.past.over(&places.files) {
            tracing::error!(%error, "an undo may not outlast a power cut");
        }
        // What it went back to is still among the states before, from where it was copied.
        if let Err(error) = self.past.tidy(&places.files) {
            tracing::error!(%error, "a state that is the folder as it is now is left in its history");
        }
        Ok(true)
    }

    /// Keeps the folder as it is, before the first change since a build began to read it.
    pub(super) fn keep(&self) -> exn::Result<(), Error> {
        self.past.keep(&self.places.files, &self.files())
    }
}
