mod label;
#[cfg(test)]
mod tests;

use std::time::SystemTime;

use disk::whole;
use exn::{OptionExt, ResultExt};
use model::{Handle, Hash};
use russh::keys::PublicKey;
use russh::keys::ssh_key::Fingerprint;
use russh::keys::{Algorithm, PrivateKey};
use ssh_key::{HashAlg, rand_core::CryptoRng};

use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::error::Error;
use crate::kept::{self, All, Kept};
use crate::layout::Layout;
pub use label::{Label, Name, Which};

/// The accounts: which key belongs to which handle. One file per key, named by the key's hash, so finding a key
/// is one read and no key can belong to two.
#[derive(Debug, Clone)]
pub struct Keys {
    layout: Layout,
}

/// A key and whose it is, as its file holds it: JSON.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    /// The writer.
    #[serde_as(as = "DisplayFromStr")]
    pub handle: Handle,
    /// Their key.
    pub key: PublicKey,
}

impl Account {
    /// Whether this is their key, whatever comment either was written with.
    #[must_use]
    pub fn holds(&self, key: &PublicKey) -> bool {
        self.key.key_data() == key.key_data()
    }
}

impl Keys {
    /// The accounts kept in `layout`.
    #[must_use]
    pub fn new(layout: Layout) -> Self {
        Self { layout }
    }

    /// Whose key this is; `None` when it is no one's.
    ///
    /// # Errors
    /// When the accounts cannot be read.
    pub fn find(&self, key: &PublicKey) -> exn::Result<Option<Handle>, Error> {
        Ok(self.account(key)?.read()?.map(|account| account.handle))
    }

    /// Gives a key to a handle, which may have others. Its comment is not kept: it often names a person and their computer.
    ///
    /// # Errors
    /// When someone has the key, or it cannot be written.
    pub fn add(&self, account: &Account) -> exn::Result<(), Error> {
        let mut account = account.clone();
        account.key.set_comment("");
        let kept = self.account(&account.key)?;
        if !kept.exists()? {
            // Left by whoever had the key before.
            self.label(&account.key)?.delete()?;
        }
        if kept.create(&account)? {
            return Ok(());
        }
        let there = kept.read()?.ok_or_raise(|| Error::Keep { path: self.layout.keys() })?;
        Err(Error::Taken { handle: there.handle }.into())
    }

    /// Takes a key off its account; what was published stays.
    ///
    /// # Errors
    /// When no one has it, or it cannot be deleted.
    pub fn remove(&self, key: &PublicKey) -> exn::Result<(), Error> {
        if self.take(key)? { Ok(()) } else { Err(Error::Stranger.into()) }
    }

    /// The same for who wants it gone, whoever took it: `false` when no one had it.
    pub(crate) fn take(&self, key: &PublicKey) -> exn::Result<bool, Error> {
        // Last, so that one who is told it failed still has the key.
        self.label(key)?.delete()?;
        self.account(key)?.delete()
    }

    /// Every account, by handle.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn list(&self) -> exn::Result<All<Account>, Error> {
        let mut list = All::default();
        for hash in kept::names::<Hash>(&self.layout.keys())? {
            list.take(Kept::<Account>::at(self.layout.keys().join(hash.to_string())).read());
        }
        list.there.sort_by(|a, b| a.handle.cmp(&b.handle));
        Ok(list)
    }

    /// The key that is shown like this.
    ///
    /// # Errors
    /// When no one has it, or it may be one that cannot be read.
    pub fn printed(&self, print: &Fingerprint) -> exn::Result<PublicKey, Error> {
        let mut list = self.list()?;
        let one = list.there.into_iter().find(|account| account.key.fingerprint(print.algorithm()) == *print);
        one.map(|account| account.key).ok_or_else(|| list.bad.pop().unwrap_or_else(|| Error::Stranger.into()))
    }

    /// The server's own key, made on the first run.
    ///
    /// # Errors
    /// When it cannot be read or made.
    pub fn host(&self, random: &mut impl CryptoRng) -> exn::Result<PrivateKey, Error> {
        let path = self.layout.host_key();
        let failed = || Error::Keep { path: path.clone() };
        if path.try_exists().or_raise(failed)? {
            return PrivateKey::read_openssh_file(&path).or_raise(failed);
        }
        let key = PrivateKey::random(random, Algorithm::Ed25519).or_raise(failed)?;
        let text = key.to_openssh(ssh_key::LineEnding::LF).or_raise(failed)?;
        whole::written(&path, text.as_bytes()).or_raise(failed)?.persist_noclobber(&path).or_raise(failed)?;
        whole::settle(&path).or_raise(failed)?;
        Ok(key)
    }

    /// How a key is shown to people, as `ssh-keygen -l` does.
    #[must_use]
    pub fn print(key: &PublicKey) -> String {
        key.fingerprint(HashAlg::Sha256).to_string()
    }

    /// When the file that gives it to its handle was written.
    pub(crate) fn written(&self, key: &PublicKey) -> exn::Result<SystemTime, Error> {
        self.account(key)?.written()
    }

    /// What is known of the computer it is on.
    pub(crate) fn label(&self, key: &PublicKey) -> exn::Result<Kept<Label>, Error> {
        Ok(Kept::at(self.layout.labels().join(Self::file(key)?)))
    }

    fn account(&self, key: &PublicKey) -> exn::Result<Kept<Account>, Error> {
        Ok(Kept::at(self.layout.keys().join(Self::file(key)?)))
    }

    fn file(key: &PublicKey) -> exn::Result<String, Error> {
        let bytes = key.to_bytes().or_raise(|| Error::Key)?;
        Ok(Hash::of(&bytes).to_string())
    }
}
