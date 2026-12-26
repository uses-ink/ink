use std::time::Duration;

use russh::keys::PublicKey;

use super::{Door, Shut};
use crate::error::Error;
use crate::keys::{Account, Name};
use crate::writers::Pass;

/// How a device that cannot type at `join@` comes in: it signs in once with a word of its writer as its user name.
impl Door {
    /// Makes a word for a writer who came in with `used`, good for `life`. It blocks.
    ///
    /// # Errors
    /// When that computer is theirs no more, or they have no room for another.
    pub(crate) fn pass(&self, used: &Account, life: Duration) -> Result<Pass, Shut> {
        let _changing = self.changing();
        let _hold = self.writers.entered(used)?;
        self.named(&self.own(used)?, None)?;
        let since = self.writers.since(used)?;
        let pass = Pass::random(&mut rand::rng());
        self.passes.keep(&pass, used.clone(), since, life);
        Ok(pass)
    }

    /// Whether a device may sign in with this word now. It blocks.
    pub(crate) fn good(&self, pass: &Pass) -> bool {
        self.passes
            .held(pass)
            .is_some_and(|held| self.writers.since(&held.maker).is_ok_and(|since| since == held.since))
    }

    /// Lets in the key, no one's yet, of a device that has signed with it and came with this word, which is used up then. It
    /// blocks.
    ///
    /// # Errors
    /// [`Shut::Out`] when no such word waits, or the key has become someone's; else why it does not come in, and the word
    /// waits on.
    pub(crate) fn redeem(&self, pass: &Pass, key: &PublicKey) -> Result<(Account, Name), Shut> {
        let _changing = self.changing();
        // Looked for under the lock: of two at once, one finds it.
        let held = self.passes.held(pass).ok_or(Shut::Out)?;
        let _hold = self.writers.entered(&held.maker).map_err(|error| match &*error {
            Error::Closed { .. } | Error::Stranger => Shut::Out,
            _ => error.into(),
        })?;
        // Its maker was away meanwhile: the word ends with that.
        if self.writers.since(&held.maker)? != held.since {
            self.passes.end(&held.maker.handle);
            return Err(Shut::Out);
        }
        let handle = held.maker.handle.clone();
        let all = self.own(&held.maker)?;
        let name = self.named(&all, None)?;
        let account = Account { handle, key: key.clone() };
        self.writers.keys().add(&account).map_err(|error| match &*error {
            // Since it was looked up: the next time it goes where it belongs.
            Error::Taken { .. } => Shut::Out,
            _ => error.into(),
        })?;
        self.labelled(&account, name.clone());
        self.passes.end(&account.handle);
        Ok((account, name))
    }
}
