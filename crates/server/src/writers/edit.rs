use std::time::SystemTime;

use disk::Hold;
use exn::OptionExt;
use model::Handle;
use russh::keys::PublicKey;

use super::{Writer, Writers};
use crate::error::Error;
use crate::keys::Account;
use crate::layout::Layout;

/// When the two files that make a key a writer's were written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Since([SystemTime; 2]);

/// What is known of a writer is read, changed and written back by the server and by the host's commands: each with the
/// writer's lock, or one would undo what the other did. Asking for it again while it is held waits for good.
impl Writers {
    /// Changes what is known of a writer, and gives what the change says of it.
    pub(super) fn edit<T>(&self, handle: &Handle, change: impl FnOnce(&mut Writer) -> T) -> exn::Result<T, Error> {
        self.rewrite(&self.held(handle)?, handle, change)
    }

    /// The lock of one who is a writer: all that decides about them is done with it, one at a time.
    pub(super) fn held(&self, handle: &Handle) -> exn::Result<Hold, Error> {
        match self.layout.hold(handle)? {
            Some(hold) => Ok(hold),
            None => Err(Error::Nobody { handle: handle.clone() }.into()),
        }
    }

    /// Makes sure that this key is this writer's still, and that they are here.
    ///
    /// # Errors
    /// When the key is not theirs, they are gone, or that cannot be read.
    pub fn stands(&self, account: &Account) -> exn::Result<(), Error> {
        let Account { handle, key } = account;
        if self.closed(handle)? {
            exn::bail!(Error::Closed { handle: handle.clone() });
        }
        if self.keys.find(key)?.as_ref() != Some(handle) {
            exn::bail!(Error::Stranger);
        }
        Ok(())
    }

    /// What makes this key theirs, as it [`stands`](Self::stands) now: it is another once the key was taken and given back,
    /// or they were closed and reopened, by this program or by the host's.
    ///
    /// # Errors
    /// As [`stands`](Self::stands).
    pub(crate) fn since(&self, account: &Account) -> exn::Result<Since, Error> {
        self.stands(account)?;
        Ok(Since([self.keys.written(&account.key)?, self.writer(&account.handle).written()?]))
    }

    /// The lock of a writer for one who came in with this key, which nobody can remove meanwhile.
    ///
    /// # Errors
    /// As [`stands`](Self::stands).
    pub(crate) fn entered(&self, account: &Account) -> exn::Result<Hold, Error> {
        let hold = self.layout.hold(&account.handle)?.ok_or_raise(|| Error::Stranger)?;
        self.stands(account)?;
        Ok(hold)
    }

    /// Removes a key, whoever has it, and says who had it; what it published stays. Once this is done, nothing that key asked for later is
    /// done.
    ///
    /// # Errors
    /// When no one has it, or it cannot be deleted.
    pub fn part(&self, key: &PublicKey) -> exn::Result<Handle, Error> {
        let handle = self.keys.find(key)?.ok_or_raise(|| Error::Stranger)?;
        let _hold = self.layout.hold(&handle)?;
        self.keys.remove(key)?;
        Ok(handle)
    }

    /// The same for who holds the writer already.
    pub(super) fn rewrite<T>(
        &self,
        _hold: &Hold,
        handle: &Handle,
        change: impl FnOnce(&mut Writer) -> T,
    ) -> exn::Result<T, Error> {
        let Some(mut writer) = self.find(handle)? else { exn::bail!(Error::Nobody { handle: handle.clone() }) };
        let said = change(&mut writer);
        self.writer(handle).replace(&writer)?;
        Ok(said)
    }

    /// The lock of one who may not be a writer yet. Their folder is made for it, and goes again if they do not get in.
    pub(super) fn reserve(&self, handle: &Handle) -> exn::Result<Hold, Error> {
        loop {
            Layout::make(&self.layout.writer(handle))?;
            // Gone between the two when another who did not get in has just given the name up.
            if let Some(hold) = self.layout.hold(handle)? {
                return Ok(hold);
            }
        }
    }
}
