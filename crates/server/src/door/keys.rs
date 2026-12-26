use std::cmp::Reverse;
use std::sync::{MutexGuard, PoisonError};

use jiff::{SignedDuration, Timestamp};
use model::{Guess, Handle, Near, Why};
use russh::keys::PublicKey;

use super::{Door, Shut};
use crate::error::Error;
use crate::keys::{Account, Label, Name, Which};
use crate::writers::Code;

/// A computer of a writer: the key on it, and what is known of it.
#[derive(Debug, Clone)]
pub(crate) struct Computer {
    pub key: PublicKey,
    pub label: Label,
}

/// What a writer does with their own keys.
impl Door {
    /// The keys of a writer. It blocks.
    ///
    /// # Errors
    /// When they cannot be read.
    fn keys(&self, handle: &Handle) -> Result<Vec<PublicKey>, Shut> {
        let all = self.writers.keys().list()?.there;
        Ok(all.into_iter().filter(|account| account.handle == *handle).map(|account| account.key).collect())
    }

    /// The computers of a writer who came in with `used`: that one first, then those that were here last. It blocks.
    ///
    /// # Errors
    /// When they cannot be read.
    pub(crate) fn computers(&self, used: &Account) -> Result<Vec<Computer>, Shut> {
        let _changing = self.changing();
        let mut all = self.own(used)?;
        all.sort_by_key(|one| (!used.holds(&one.key), Reverse(one.label.used)));
        Ok(all)
    }

    /// Notes that the computer they came in with is here `now`. It blocks.
    ///
    /// # Errors
    /// When that cannot be written.
    pub(crate) fn seen(&self, used: &Account, now: Timestamp) -> Result<(), Shut> {
        const FRESH: SignedDuration = SignedDuration::from_hours(1);
        let kept = self.writers.keys().label(&used.key)?;
        let label = kept.read()?;
        if label.and_then(|label| label.used).is_some_and(|last| now.duration_since(last) < FRESH) {
            return Ok(());
        }
        let _changing = self.changing();
        // Read again: it may have another name by now.
        let label = match kept.read()? {
            Some(label) => label,
            None => self.own(used)?.into_iter().find(|one| used.holds(&one.key)).ok_or(Shut::Out)?.label,
        };
        Ok(kept.replace(&Label { used: Some(now), ..label })?)
    }

    /// Lets in the computer that waits under this code for a writer who came in with `used`, and gives its name. It blocks.
    ///
    /// # Errors
    /// When none does, or they may have no more, or have one of that name.
    pub(crate) fn pair(&self, used: &Account, code: &Code, name: Option<Name>) -> Result<Name, Shut> {
        let _changing = self.changing();
        let _hold = self.writers.entered(used)?;
        let all = self.own(used)?;
        if all.len() >= self.terms.keys {
            return Err(Shut::Many(self.terms.keys));
        }
        let names: Vec<&Name> = all.iter().map(|one| &one.label.name).collect();
        let name = match name {
            Some(name) if names.contains(&&name) => return Err(Shut::Same(name)),
            Some(name) => name,
            None => Name::unlike(&names)?,
        };
        let (account, tell) = self.pairs.take(&used.handle, code).ok_or_else(|| Shut::Alone(code.clone()))?;
        self.writers.keys().add(&account).map_err(|error| match &*error {
            Error::Taken { handle } => Shut::Elsewhere(handle.clone()),
            _ => error.into(),
        })?;
        let label = Label { name: name.clone(), used: None };
        if let Err(error) = self.writers.keys().label(&account.key).and_then(|kept| kept.replace(&label)) {
            // The computer is in all the same, and gets a name when it is next looked for.
            tracing::error!(handle = %used.handle, error = %Why::of(&error), "the name of a computer could not be written");
        }
        // They may have left; the key is good all the same.
        let _ = tell.send(());
        Ok(name)
    }

    /// Gives a computer of theirs another name, the one they are on if none is named, and gives its old one. It blocks.
    ///
    /// # Errors
    /// When there is none, or another has that name.
    pub(crate) fn call(&self, used: &Account, which: Option<&Which>, name: Name) -> Result<Name, Shut> {
        let _changing = self.changing();
        let _hold = self.writers.entered(used)?;
        let all = self.own(used)?;
        let one = match which {
            Some(which) => Self::meant(&all, which)?,
            None => all.iter().find(|one| used.holds(&one.key)).ok_or(Shut::Out)?,
        };
        if all.iter().any(|other| other.label.name == name && other.key != one.key) {
            return Err(Shut::Same(name));
        }
        self.writers.keys().label(&one.key)?.replace(&Label { name, ..one.label.clone() })?;
        Ok(one.label.name.clone())
    }

    /// Removes a computer of a writer who came in with `used`, and gives its name. It blocks.
    ///
    /// # Errors
    /// When it is not theirs, or the one they are on, so that they always have one left.
    pub(crate) fn part(&self, used: &Account, which: &Which) -> Result<Name, Shut> {
        let _changing = self.changing();
        let _hold = self.writers.entered(used)?;
        let all = self.own(used)?;
        let one = Self::meant(&all, which)?;
        if used.holds(&one.key) {
            return Err(Shut::Used);
        }
        self.writers.keys().remove(&one.key)?;
        self.removed.notify_waiters();
        Ok(one.label.name.clone())
    }

    fn meant<'a>(all: &'a [Computer], which: &Which) -> Result<&'a Computer, Shut> {
        let (found, written, near) = match which {
            Which::Name(name) => (
                all.iter().find(|one| one.label.name == *name),
                name.to_string(),
                Near::of(name.as_str(), all.iter().map(|one| one.label.name.as_str())),
            ),
            Which::Print(print) => (
                all.iter().find(|one| one.key.fingerprint(print.algorithm()) == *print),
                print.to_string(),
                Near::default(),
            ),
        };
        found.ok_or_else(|| Shut::Foreign(Guess { written, near }))
    }

    /// The computers of a writer, as long as the one they came with is among them: it may be gone since. One without a name
    /// that can be read gets one.
    fn own(&self, used: &Account) -> Result<Vec<Computer>, Shut> {
        let keys = self.keys(&used.handle)?;
        if !keys.iter().any(|key| used.holds(key)) {
            return Err(Shut::Out);
        }
        let labels = |key: PublicKey| {
            // One that cannot be read must not keep a writer from shutting that computer out.
            let label = self.writers.keys().label(&key)?.read().unwrap_or_else(|error| {
                tracing::error!(handle = %used.handle, error = %Why::of(&error), "the name of a computer could not be read");
                None
            });
            Ok((label, key))
        };
        let read: Vec<(Option<Label>, PublicKey)> = keys.into_iter().map(labels).collect::<Result<_, Shut>>()?;
        let (known, bare): (Vec<_>, Vec<_>) = read.into_iter().partition(|(label, _)| label.is_some());
        let mut all: Vec<Computer> =
            known.into_iter().filter_map(|(label, key)| Some(Computer { key, label: label? })).collect();
        for (_, key) in bare {
            let name = Name::unlike(&all.iter().map(|one| &one.label.name).collect::<Vec<_>>())?;
            let label = Label { name, used: None };
            self.writers.keys().label(&key)?.replace(&label)?;
            all.push(Computer { key, label });
        }
        Ok(all)
    }

    fn changing(&self) -> MutexGuard<'_, ()> {
        self.changing.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use camino::Utf8PathBuf;
    use russh::keys::ssh_key::HashAlg;
    use russh::keys::{Algorithm, PrivateKey};
    use tokio::sync::oneshot::error::TryRecvError;

    use super::{Account, Door, Shut, Which};
    use crate::door::Terms;
    use crate::{Github, Layout, Writers};

    #[test]
    fn two_computers_that_shut_each_other_out_leave_one_in() {
        let temp = tempfile::tempdir().unwrap();
        let writers = Writers::new(Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap()));
        let github = Github::new("http://localhost".parse().unwrap());
        let door = Door::new(writers, Some(github), Terms { tries: NonZeroU32::MIN, gifts: 0, keys: 3, contact: None });
        let [old, new] = [(); 2].map(|()| {
            let mut key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap().public_key().clone();
            let account = Account { handle: "wren".parse().unwrap(), key: key.clone() };
            // As the host gives it: a client never shows the comment.
            key.set_comment("wren@home");
            door.writers.admit(&Account { key, ..account.clone() }).unwrap();
            account
        });
        let print = |account: &Account| Which::Print(account.key.fingerprint(HashAlg::Sha256));
        door.part(&old, &print(&new)).unwrap();
        // Its connection may be open still.
        assert!(matches!(door.part(&new, &print(&old)), Err(Shut::Out)));
        // One whose key became another's while it waited is told so.
        let key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap().public_key().clone();
        let mut wait = door.wait(Account { handle: old.handle.clone(), key: key.clone() }).unwrap();
        door.writers.admit(&Account { handle: "mira".parse().unwrap(), key }).unwrap();
        assert!(matches!(door.pair(&old, &wait.code, None), Err(Shut::Elsewhere(_))));
        assert_eq!(wait.told.try_recv(), Err(TryRecvError::Closed));
        assert!(matches!(door.pair(&new, &"tidy-otter".parse().unwrap(), None), Err(Shut::Out)));
        assert!(matches!(*door.keys(&old.handle).unwrap(), [ref key] if old.holds(key)));
        // A name that is broken is no reason to keep a writer from their computers.
        for label in std::fs::read_dir(temp.path().join("labels")).unwrap() {
            std::fs::write(label.unwrap().path(), "{").unwrap();
        }
        let all = door.computers(&old).unwrap();
        assert_eq!(all.iter().map(|one| one.label.name.as_str()).collect::<Vec<_>>(), ["computer-1"]);
    }
}
