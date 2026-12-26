use std::str::FromStr;

use camino::Utf8PathBuf;
use clap::Subcommand;
use exn::ResultExt;
use ink_server::{Account, Error, Keys, Writers};
use model::Handle;
use russh::keys::ssh_key::{self, Fingerprint};
use russh::keys::{Algorithm, PublicKey};
use show::Columns;

use super::{Command, Root};

#[derive(Debug, Subcommand)]
pub enum Change {
    /// Lets a key publish as a handle; one handle may have several.
    Add {
        /// The handle: `wren` publishes `wren.uses.ink`.
        handle: Handle,
        /// The key, in quotes, or its `.pub` file; stdin when left out.
        key: Option<Shown>,
    },
    /// Removes a key. What it published stays.
    Remove {
        /// As `keys` lists it, `SHA256:…`, or the key, or its `.pub` file; stdin when left out.
        key: Option<Which>,
    },
}

/// How the host says which key.
#[derive(Debug, Clone)]
pub enum Which {
    /// As it is listed.
    Print(Fingerprint),
    /// By the key.
    Shown(Shown),
}

/// A key.
#[derive(Debug, Clone)]
pub enum Shown {
    /// Itself.
    Key(PublicKey),
    /// More than one line given as one.
    Lines(String),
    /// The file it is in.
    File(Utf8PathBuf),
}

impl Change {
    /// Makes the change, or with none lists every key.
    pub fn run(change: Option<Self>, root: &Root) -> exn::Result<(), Error> {
        let Some(change) = change else {
            let row = |Account { handle, key }: Account| [handle.to_string(), Keys::print(&key)];
            let list = Keys::new(root.there()?).list()?;
            return Command::all(&Columns::plain(list.there.into_iter().map(row)), list.bad, "no keys yet");
        };
        match change {
            Self::Add { handle, key } => {
                let key = Shown::read(key)?;
                let print = Keys::print(&key);
                Writers::new(root.there()?).admit(&Account { handle: handle.clone(), key })?;
                Command::say(format_args!("{print} publishes as {handle}\n"))?;
            }
            Self::Remove { key } => {
                let keys = Keys::new(root.there()?);
                let key = match key {
                    Some(Which::Print(print)) => keys.printed(&print)?,
                    Some(Which::Shown(shown)) => Shown::read(Some(shown))?,
                    None => Shown::read(None)?,
                };
                Writers::new(root.there()?).part(&key)?;
                Command::say(format_args!("{} is removed\n", Keys::print(&key)))?;
            }
        }
        Ok(())
    }
}

impl FromStr for Which {
    type Err = ssh_key::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.parse() {
            Ok(print) => Ok(Self::Print(print)),
            // It does not start as a fingerprint does.
            Err(ssh_key::Error::AlgorithmUnknown) => text.parse().map(Self::Shown),
            Err(error) => Err(error),
        }
    }
}

impl FromStr for Shown {
    type Err = ssh_key::Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // A kind of key and a blank open no name of a file: one with a mistake in it is said to be a key all the same.
        match text.trim().split_once(char::is_whitespace) {
            Some((kind, _)) if kind.parse::<Algorithm>().is_ok() => match text.trim() {
                lines if lines.contains('\n') => Ok(Self::Lines(lines.to_owned())),
                line => PublicKey::from_openssh(line).map(Self::Key),
            },
            _ => Ok(Self::File(text.into())),
        }
    }
}

impl Shown {
    fn read(shown: Option<Self>) -> exn::Result<PublicKey, Error> {
        let text = match shown {
            Some(Self::Key(key)) => return Ok(key),
            Some(Self::Lines(text)) => text,
            Some(Self::File(path)) => std::fs::read_to_string(&path).or_raise(|| Error::File { path })?,
            None => std::io::read_to_string(std::io::stdin()).or_raise(|| Error::Stdin)?,
        };
        Self::one(&text)
    }

    /// The key that is all there is in a text. What stands on further lines would pass for its comment, and be left out.
    fn one(text: &str) -> exn::Result<PublicKey, Error> {
        let mut lines = text.trim().lines();
        let key = lines.next().unwrap_or_default();
        let more: Vec<_> = lines.collect();
        if more.iter().any(|line| PublicKey::from_openssh(line.trim()).is_ok()) {
            exn::bail!(Error::Several);
        }
        if !more.is_empty() {
            exn::bail!(Error::Key);
        }
        PublicKey::from_openssh(key).or_raise(|| Error::Key)
    }
}
