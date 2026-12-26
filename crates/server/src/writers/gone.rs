use disk::Hold;
use jiff::Timestamp;
use model::{Handle, Why};
use serde::{Deserialize, Serialize};
use strum::Display;

use super::{Writer, Writers};
use crate::error::Error;
use crate::kept::{All, Kept};
use crate::keys::Account;

/// Why a writer is here no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Display)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Gone {
    /// The host shut them out. What they sent is kept, for the host to look at.
    Closed,
    /// They left, and nothing of theirs is kept but the name.
    Left,
}

/// What it takes for one to come back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Return {
    /// Nothing: they were not gone.
    Here,
    /// Nothing more: they have their key.
    Back,
    /// A key: they have none any more.
    Keyless,
}

impl Writers {
    /// Whether they are here no more.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn closed(&self, handle: &Handle) -> exn::Result<bool, Error> {
        Ok(self.gone(handle)?.is_some())
    }

    /// Shuts a writer out and takes their site down. What they sent stays, and so do the name and their keys: whoever
    /// comes with one is told, and gets no other name with it. One who has left stays so; which of both it is, is given.
    ///
    /// # Errors
    /// When there is no such writer, or something cannot be deleted.
    pub fn close(&self, handle: &Handle) -> exn::Result<Gone, Error> {
        let hold = self.held(handle)?;
        // First: a build that ends after this takes its own site down.
        let gone = self.mark(&hold, handle, |writer| *writer.gone.get_or_insert(Gone::Closed))?;
        match gone {
            Gone::Left => self.sweep(&hold, handle),
            Gone::Closed => self.layout.unpublish(&hold, handle),
        }
        .map(|_| gone)
    }

    /// Deletes a writer the host has closed, as if they had left. `false` when some of what was theirs is on the disk
    /// still, out of its place, and goes with the next sweep.
    ///
    /// # Errors
    /// When there is no such writer, they are not closed, or something cannot be deleted.
    pub fn delete(&self, handle: &Handle) -> exn::Result<bool, Error> {
        let hold = self.held(handle)?;
        if self.find(handle)?.is_some_and(|writer| writer.gone.is_none()) {
            exn::bail!(Error::Open { handle: handle.clone() });
        }
        self.depart(&hold, handle)
    }

    /// Deletes a writer who wants to leave: their site, what they sent, their invites and keys. The name goes to nobody
    /// else, or whoever took it would have all links to them. The keys go last, so that they can try again if this
    /// fails.
    ///
    /// # Errors
    /// When something cannot be deleted.
    pub(crate) fn leave(&self, handle: &Handle) -> exn::Result<(), Error> {
        self.depart(&self.held(handle)?, handle).map(drop)
    }

    /// Marks a writer who came in with this key as one who left, so that whatever else they asked for comes too late.
    ///
    /// # Errors
    /// When the key is not theirs any more, or it cannot be written.
    pub(crate) fn quit(&self, account: &Account) -> exn::Result<(), Error> {
        let hold = self.entered(account)?;
        self.rewrite(&hold, &account.handle, |writer| writer.gone = Some(Gone::Left))
    }

    /// Finishes with one who is gone, if they are: whoever shut them out may have been stopped halfway, or a build have
    /// written something of theirs since.
    ///
    /// # Errors
    /// When something cannot be read or deleted.
    pub(crate) fn finish(&self, handle: &Handle) -> exn::Result<(), Error> {
        // Read before the lock is asked for: most are here, and one that cannot be read is named by what cannot be.
        if self.gone(handle)?.is_none() {
            return Ok(());
        }
        // With no folder of theirs there is nobody to finish with.
        self.layout.hold(handle)?.map_or(Ok(()), |hold| self.conclude(&hold, handle))
    }

    fn conclude(&self, hold: &Hold, handle: &Handle) -> exn::Result<(), Error> {
        match self.find(handle)? {
            Some(Writer { gone: Some(Gone::Left), .. }) => self.sweep(hold, handle).map(drop),
            Some(Writer { gone: Some(Gone::Closed), .. }) => self.layout.unpublish(hold, handle).map(drop),
            Some(Writer { gone: None, .. }) | None => Ok(()),
        }
    }

    pub(crate) fn gone(&self, handle: &Handle) -> exn::Result<Option<Gone>, Error> {
        Ok(self.find(handle)?.and_then(|writer| writer.gone))
    }

    /// Lets one who is gone have their name again, and makes the site of what they sent due `now`.
    ///
    /// # Errors
    /// When there is no such writer, or it cannot be written.
    pub fn reopen(&self, handle: &Handle, now: Timestamp) -> exn::Result<Return, Error> {
        let hold = self.held(handle)?;
        if self.gone(handle)?.is_none() {
            return Ok(Return::Here);
        }
        self.conclude(&hold, handle)?;
        // First: one who is here again and whose site nobody knows to be due would have none until they send something.
        if self.layout.sent(handle) {
            Kept::at(self.layout.ahead(handle)).replace(&now)?;
        }
        self.mark(&hold, handle, |writer| writer.gone = None)?;
        let keyed = self.keys.list()?.there.iter().any(|account| account.handle == *handle);
        Ok(if keyed { Return::Back } else { Return::Keyless })
    }

    pub(super) fn depart(&self, hold: &Hold, handle: &Handle) -> exn::Result<bool, Error> {
        self.mark(hold, handle, |writer| writer.gone = Some(Gone::Left))?;
        self.sweep(hold, handle)
    }

    /// Changes whether they are gone, and asks for a backup that knows it: before, for who is stopped right after, and
    /// again, for a backup that began in between.
    fn mark<T>(&self, hold: &Hold, handle: &Handle, change: impl FnOnce(&mut Writer) -> T) -> exn::Result<T, Error> {
        let parted = Kept::at(self.layout.parted());
        parted.replace(&())?;
        // One that failed may be on the disk all the same.
        let done = self.rewrite(hold, handle, change);
        parted.replace(&())?;
        done
    }

    fn sweep(&self, hold: &Hold, handle: &Handle) -> exn::Result<bool, Error> {
        let all = self.layout.erase(hold, handle)?;
        for invite in self.unused(handle)? {
            self.open(&invite).delete()?;
        }
        self.lock_out(handle)?;
        Ok(all)
    }

    fn lock_out(&self, handle: &Handle) -> exn::Result<(), Error> {
        let All { there, bad } = self.keys.list()?;
        for error in &bad {
            // It lets nobody in, and if it is theirs and is put right, the name is gone all the same.
            tracing::error!(%handle, error = %Why::of(error), "whether this key was theirs is not known, and it is left");
        }
        there
            .iter()
            .filter(|account| account.handle == *handle)
            .try_for_each(|account| self.keys.take(&account.key).map(drop))
    }
}
