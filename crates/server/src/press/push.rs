use std::sync::Arc;

use disk::Tally;
use exn::ResultExt;
use git::{Intake, Limits, Note, Repo};
use tokio::io::{AsyncRead, AsyncWrite};

use super::lane::{Heard, Pass};
use super::{Desk, Press, Share};
use crate::error::Error;

/// A push on its way. The writer's next one waits until it is answered, or takes over if this one's client falls silent.
pub struct Pushing<'a, R, W> {
    intake: Intake<Heard<R>, Heard<W>>,
    pass: Pass<'a>,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Pushing<'_, R, W> {
    /// Puts what is pushed in the folder; `None` when that leaves nothing to build.
    ///
    /// # Errors
    /// When there is no one to answer any more, or something broke here.
    pub async fn take(&mut self, press: &Press, desk: &Desk) -> exn::Result<Option<Tally<Note>>, git::Error> {
        let room = desk.inbox.most();
        let busy = self.pass.busy();
        let turn = async {
            // All of the pack is here: the client waits for this side now.
            busy();
            let turn = press.bench.turn().await;
            (press.bench.lend(press.worker.reading(room)).await, turn)
        };
        self.intake.take(|repo, tip, old| press.worker.unpack(repo, tip, old, room), turn).await
    }

    /// Whether a newer push took over.
    pub fn taken(&self) -> bool {
        self.pass.taken()
    }

    /// Tells git whether the site is `live`, and says whether all that was pushed is.
    ///
    /// # Errors
    /// When git is gone, or something broke here.
    pub async fn end(self, live: bool) -> exn::Result<bool, git::Error> {
        self.intake.end(live).await
    }
}

impl Press {
    /// Starts to take a push, which has the turn that `pass` is.
    ///
    /// # Errors
    /// When the writer's repository cannot be made or opened.
    pub fn push<'a, R, W>(&self, desk: &Desk, pass: Pass<'a>, from: R, to: W) -> exn::Result<Pushing<'a, R, W>, Error>
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        tokio::task::block_in_place(|| self.here(&desk.handle))?;
        let path = self.layout.repo(&desk.handle);
        let opened = tokio::task::block_in_place(|| Repo::open(&path)).or_raise(|| Error::Keep { path })?;
        let Share { repo, push, said, notes, .. } = self.share;
        let limits = Limits { bytes: repo, said, notes, wait: self.worker.time, whole: push };
        let intake = Intake::new(opened, Arc::clone(&desk.inbox), limits, pass.heard(from), pass.heard(to));
        Ok(Pushing { intake, pass })
    }
}
