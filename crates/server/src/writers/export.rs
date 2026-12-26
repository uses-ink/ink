//! All that is a writer's, as one tar.

#[cfg(test)]
mod tests;

use std::io::Write;

use disk::Snapshot;
use exn::{Exn, ResultExt};
use model::{Handle, Why};

use super::Writers;
use crate::error::Error;

/// What there was of a writer when it was asked for, ready to be written out. It holds nobody up.
pub struct Export {
    handle: Handle,
    snapshot: Snapshot,
    /// What of theirs could not be read: the rest is written all the same.
    bad: Vec<Exn<Error>>,
}

impl Writers {
    /// Takes all of a writer, here or closed, with a key or without: their folder, what they pushed, what is known of
    /// them, their keys with the names of their computers, and a `README` that says what is what. Their lock is held
    /// only while that is set aside.
    ///
    /// # Errors
    /// When there is no such writer, or something cannot be read. Of one who left, nothing but their name is left.
    pub fn export(&self, handle: &Handle) -> exn::Result<Export, Error> {
        let hold = self.held(handle)?;
        // A folder with nothing known of them is that of one who got no further than wanting the name.
        if self.find(handle)?.is_none() {
            exn::bail!(Error::Nobody { handle: handle.clone() });
        }
        let snapshot = self.layout.snapshot(&hold, handle)?;
        let (mut keys, mut bad, list) = (String::new(), Vec::new(), self.keys.list()?);
        for error in &list.bad {
            // It does not say whose it is, so it is no failure of theirs.
            tracing::warn!(%handle, error = %Why::of(error), "a key file that cannot be read may be theirs: the tar lacks it");
        }
        for account in list.there.into_iter().filter(|account| account.handle == *handle) {
            let mut key = account.key;
            match self.keys.label(&key)?.read() {
                Ok(label) => key.set_comment(label.map_or_else(String::new, |label| label.name.to_string())),
                Err(error) => bad.push(error),
            }
            keys.push_str(&key.to_openssh().or_raise(|| Error::Key)?);
            keys.push('\n');
        }
        let add = |name, text: &str| {
            let path = snapshot.path().join(handle.as_str()).join(name);
            std::fs::write(path, text).or_raise(|| Error::Keep { path: self.layout.scratch() })
        };
        add(Export::README, include_str!("export/README"))?;
        if !keys.is_empty() {
            add(Export::KEYS, &keys)?;
        }
        Ok(Export { handle: handle.clone(), snapshot, bad })
    }
}

impl Export {
    /// The file of their keys, a line for each as `authorized_keys` has them.
    const KEYS: &str = "keys";
    /// The file that says what each of the others is.
    const README: &str = "README";

    /// Writes it as a tar with all under `<handle>/`. No link is followed.
    ///
    /// # Errors
    /// When not all of it could be written.
    pub fn write(&mut self, out: impl Write) -> exn::Result<(), Error> {
        let failed = || Error::Reply;
        let mut tar = tar::Builder::new(out);
        tar.follow_symlinks(false);
        let name = self.handle.as_str();
        tar.append_dir_all(name, self.snapshot.path().join(name)).or_raise(failed)?;
        tar.into_inner().and_then(|mut out| out.flush()).or_raise(failed)
    }

    /// Lets go of what was set aside, once it is written.
    ///
    /// # Errors
    /// When something of theirs could not be read, and so is not in it.
    pub fn end(mut self) -> exn::Result<(), Error> {
        if let Err(error) = self.snapshot.close() {
            tracing::warn!(%error, "what was set aside for the tar is left in scratch, and goes with the next sweep");
        }
        self.bad.pop().map_or(Ok(()), Err)
    }
}
