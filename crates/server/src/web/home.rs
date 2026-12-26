use std::process::Stdio;
use std::time::Duration;

use ::home::Here;
use disk::{Boot, Pack, Sight, Squeeze};
use exn::ResultExt;
use model::{Handle, Media};
use tokio::process::Command;
use tokio::time::timeout;

use super::Web;
use crate::error::Error;
use crate::kept::Kept;
use crate::layout::Layout;
use crate::press::made::{Made, Program};

/// Whose site it is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Whose {
    /// ink's own, at the domain itself.
    Ink,
    /// A writer's, at their name under it.
    Writer(Handle),
}

/// What became of ink's own pages since the start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Own {
    /// What is there is what there is to be.
    #[default]
    Settled,
    /// They are made for the first time.
    Coming,
    /// They could not be made, which is tried again. Those of the last start may be there.
    Failed,
}

impl Own {
    /// What the server says of itself.
    pub(super) fn health(self) -> &'static str {
        match self {
            Self::Settled | Self::Coming => "ok\n",
            Self::Failed => "ok, but ink's own pages could not be built: the log says why\n",
        }
    }
}

impl Whose {
    /// What is sent with a file of theirs, `shut` when it is only for who has its address.
    pub(super) fn headers(&self, media: Media, shut: bool) -> Vec<(&'static str, &'static str)> {
        match self {
            Self::Ink => site::Headers::home(media),
            Self::Writer(_) if shut => site::Headers::shut(media),
            Self::Writer(_) => site::Headers::of(media),
        }
    }
}

impl Layout {
    /// Puts ink's own site in place, as this version of ink has it for a server that is `here`.
    ///
    /// # Errors
    /// When its files cannot be written.
    pub fn furnish(&self, here: &Here) -> exn::Result<(), Error> {
        let path = self.home();
        let failed = || Error::Keep { path: path.clone() };
        let built = ::home::Home::build(here).or_raise(failed)?;
        let mut pack = Pack::open(&path, Squeeze::default(), Boot::now()).or_raise(failed)?;
        pack.take(built.artifacts).or_raise(failed)?;
        pack.settle(None).or_raise(failed)
    }
}

impl Web {
    /// Has `program`, which is this server's own, do [`Layout::furnish`], unless the pages that are there were made by it
    /// for a server like this; whether it did. What building takes, grammars above all, would stay with whoever builds:
    /// that one ends, this one does not. It is stopped after `limit`, for whoever asks for a page waits as long.
    ///
    /// # Errors
    /// When it does not run, takes too long, or fails; then it has said why.
    pub async fn furnish(&self, program: &Program, here: &Here, limit: Duration) -> exn::Result<bool, Error> {
        let done = self.furnished(program, here, limit).await;
        self.own.send_replace(if done.is_ok() { Own::Settled } else { Own::Failed });
        done
    }

    /// Has whoever asks for a page of ink's own that is not there wait for the first [`furnish`](Self::furnish). They are at
    /// most half of `most`, the connections there may be: the others are for whoever reads a writer's site or asks
    /// whether the server is well.
    pub fn expect(&self, most: usize) {
        self.waits.add_permits(most / 2);
        self.own.send_replace(Own::Coming);
    }

    async fn furnished(&self, program: &Program, here: &Here, limit: Duration) -> exn::Result<bool, Error> {
        let path = self.layout.home();
        let failed = || Error::Keep { path: path.clone() };
        let told = serde_json::to_string(here).or_raise(failed)?;
        let made = Made::by(program, &told);
        let kept = Kept::at(path.join("made"));
        // One that cannot be read was written by another server.
        let same = kept.read().ok().flatten().as_ref() == Some(&made);
        let sound = || Sight::of(&path, self.boot.as_ref()).ok().flatten().is_some_and(|sight| sight.sound());
        if same && sound() {
            return Ok(false);
        }
        kept.delete()?;
        let mut command = Command::new(&program.path);
        command.arg("furnish").arg("--root").arg(self.layout.root());
        command.arg("--here").arg(told);
        command.env_clear().stdin(Stdio::null()).stdout(Stdio::null()).kill_on_drop(true);
        let Ok(ended) = timeout(limit, command.status()).await else { exn::bail!(Error::Slow { limit }) };
        let ended = ended.or_raise(|| Error::Worker { program: program.path.clone() })?;
        if !ended.success() {
            exn::bail!(failed());
        }
        kept.replace(&made)?;
        Ok(true)
    }
}
