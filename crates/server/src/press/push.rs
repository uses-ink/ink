use std::sync::Arc;

use disk::Tally;
use exn::ResultExt;
use git::{Intake, Limits, Note, Repo};
use model::{Handle, Why};
use tokio::io::{AsyncRead, AsyncWrite};

use super::lane::{Heard, Pass};
use super::{Desk, Press, Share};
use crate::error::Error;
use crate::layout::Layout;

/// A push on its way. The writer's next one waits until it is answered, or takes over if this one's client falls silent.
pub struct Pushing<'a, R, W> {
    intake: Intake<Heard<R>, Heard<W>>,
    // Before the pass, or the next one would be at work there already.
    _left: Left,
    pass: Pass<'a>,
}

/// What a push leaves where packs come in, which goes with it: one that was refused may leave more than a writer has room for.
struct Left {
    layout: Layout,
    handle: Handle,
}

impl Drop for Left {
    fn drop(&mut self) {
        if let Err(error) = tokio::task::block_in_place(|| self.layout.refuse(&self.handle)) {
            tracing::error!(handle = %self.handle, error = %Why::of(&error), "what a push left could not be deleted");
        }
    }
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
            let turn = press.bench.turns.turn(desk.need.rank()).await;
            (press.bench.lend(press.worker.reading(room)).await, turn)
        };
        self.intake.take(|repo, tip, old| press.worker.unpack(repo, tip, old, room), turn).await
    }

    /// Whether a newer push took over.
    pub fn taken(&self) -> bool {
        self.pass.taken()
    }

    /// Whether it was refused for want of room.
    pub fn short(&self) -> bool {
        self.intake.short()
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
        let (path, incoming) = (self.layout.repo(&desk.handle), self.layout.incoming(&desk.handle));
        let opened = tokio::task::block_in_place(|| Repo::open(&path, &incoming)).or_raise(|| Error::Keep { path })?;
        let Share { repo, push, said, notes, .. } = self.share;
        let limits = Limits { bytes: repo, said, notes, wait: self.worker.time, whole: push };
        let intake = Intake::new(opened, Arc::clone(&desk.inbox), limits, pass.heard(from), pass.heard(to));
        let left = Left { layout: self.layout.clone(), handle: desk.handle.clone() };
        Ok(Pushing { intake, _left: left, pass })
    }
}
