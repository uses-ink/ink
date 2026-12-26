mod folder;
mod limits;
mod pump;
mod steps;
#[cfg(test)]
mod tests;
mod update;

use std::sync::Arc;

use disk::{Inbox, Tally};
use exn::{IteratorExt as _, ResultExt};
use gix_hash::ObjectId;
use gix_ref::Category;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _, BufReader};
use tokio::process::Command;
use tokio::task::block_in_place;
use tokio::time::{Instant, timeout_at};

use crate::error::{Error, Refusal, Result};
use crate::line::Lines;
use crate::note::Note;
use crate::push::{Change, Push};
use crate::repo::{MAIN, Repo};
pub use limits::Limits;
use pump::Pump;

/// One push, from the first word to the answer.
pub struct Intake<R, W> {
    repo: Repo,
    inbox: Arc<Inbox>,
    limits: Limits,
    from: BufReader<R>,
    to: W,
    push: Push,
    /// Why the push as a whole is refused.
    whole: Option<Refusal>,
    /// What became of each change so far.
    each: Vec<(Change, Option<Refusal>)>,
    /// Where `main` goes if the site can be built.
    next: Option<ObjectId>,
    /// Whether files are missing from the folder that ink would have kept.
    lost: bool,
    /// Whether there was no room where packs come in.
    short: bool,
    /// When the client must be done.
    until: Instant,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Intake<R, W> {
    /// Takes what a client pushes into `repo`, and what its last commit holds into the folder.
    pub fn new(repo: Repo, inbox: Arc<Inbox>, limits: Limits, from: R, to: W) -> Self {
        let from = BufReader::new(from);
        let until = Instant::now() + limits.whole;
        Self {
            repo,
            inbox,
            limits,
            from,
            to,
            push: Push::default(),
            whole: None,
            each: Vec::new(),
            next: None,
            lost: false,
            short: false,
            until,
        }
    }

    /// Takes the push up to the folder, and says what came of it; `None` when there is nothing to build. `unpack`
    /// starts the process that runs [`Unpack`](crate::Unpack) for this commit, and the one the folder holds.
    /// It takes in the pack, and reads it once `turn` is done, which is held until all is in the folder.
    ///
    /// # Errors
    /// When there is no one to answer any more, or nothing they would understand. All else is in the answer.
    pub async fn take<T>(
        &mut self,
        unpack: impl FnOnce(&Repo, ObjectId, Option<ObjectId>) -> Command,
        turn: impl Future<Output = T>,
    ) -> Result<Option<Tally<Note>>> {
        let tip = match self.repo.tip(MAIN) {
            Ok(tip) => tip,
            Err(error) => {
                let mut lines = Lines::default();
                lines.error(&error.to_string())?;
                self.say(&lines).await?;
                return Err(error);
            }
        };
        self.say(&Push::hello(tip)?).await?;
        let push = Push::read(&mut self.from, self.limits.said);
        self.push = timeout_at(self.until, push).await.or_raise(|| Error::Gone)??;
        // It may have been long on its way: who could push when it began may be out by now.
        block_in_place(|| self.inbox.takes().map(drop)).or_raise(|| Error::Gone)?;
        let mut now = tip;
        for change in self.push.changes.clone() {
            let refused = Self::refuse(&change, now);
            if refused.is_none() {
                now = change.new;
                self.next = now;
            }
            self.each.push((change, refused));
        }
        let taken = match self.next {
            Some(new) => self.update(new, unpack, turn).await.map(Some),
            None if self.each.iter().any(|(_, refused)| refused.is_none()) => block_in_place(|| {
                let still = self.inbox.takes().or_raise(|| Error::Refused(Refusal::Barred))?;
                self.repo.forget(&still).map(|()| None)
            }),
            None => Ok(None),
        };
        match taken {
            Err(error) if !matches!(*error, Error::Gone) => {
                self.fail(&error.refusal());
                self.whole = Some(error.refusal());
                if !matches!(*error, Error::Refused(_)) {
                    return Err(match self.answer().await {
                        Ok(()) => error,
                        Err(gone) => {
                            let says = (*error).clone();
                            [error, gone].into_iter().raise(says)
                        }
                    });
                }
                Ok(None)
            }
            taken => taken,
        }
    }

    /// Whether it was refused for want of room where packs come in, which need not be the disk of what writers sent.
    #[must_use]
    pub const fn short(&self) -> bool {
        self.short
    }

    /// Answers the client, once it is known whether the site is `live`; if not, or if
    /// files were lost, `main` stays where it was, so the
    /// same can be pushed again. Says whether all that was asked for is done.
    ///
    /// # Errors
    /// When the client is gone, or `main` could not be moved.
    pub async fn end(mut self, live: bool) -> Result<bool> {
        let mut barred = false;
        let moved = match self.next.filter(|_| self.whole.is_none()) {
            // They may be out since the pack came: what is in the folder was theirs to send, and the branch is no more.
            Some(new) if live && !self.lost => block_in_place(|| {
                let still = self.inbox.takes().ok();
                barred = still.is_none();
                still.map_or(Ok(()), |still| self.repo.publish(new, &still))
            }),
            _ => Ok(()),
        };
        if barred {
            self.fail(&Refusal::Barred);
        } else if moved.is_err() {
            self.fail(&Refusal::Here);
        } else if !live {
            self.fail(&Refusal::Unbuilt);
        } else if self.lost {
            self.fail(&Refusal::Part);
        }
        self.answer().await?;
        moved?;
        if self.push.packed() && self.next.is_none() {
            // It is still sending what was refused, and hears the answer only once all is sent.
            let most = Pump::most(self.limits.bytes, self.limits.bytes);
            let _ = self.pump().pass(&mut self.from, tokio::io::sink(), most).await;
        }
        Ok(self.each.iter().all(|(_, refused)| refused.is_none()))
    }

    /// Why a change is not made: ink has one branch.
    fn refuse(change: &Change, tip: Option<ObjectId>) -> Option<Refusal> {
        if change.name.as_bstr() == MAIN {
            return (change.old != tip).then_some(Refusal::Moved);
        }
        Some(match change.name.category_and_short_name() {
            Some((Category::LocalBranch, name)) => Refusal::Branch { name: name.to_string() },
            _ => Refusal::Ref,
        })
    }

    /// Refuses all that was not refused yet.
    fn fail(&mut self, why: &Refusal) {
        for (_, refused) in &mut self.each {
            refused.get_or_insert_with(|| why.clone());
        }
    }

    fn pump(&self) -> Pump {
        Pump { wait: self.limits.wait, whole: self.limits.whole, until: self.until }
    }

    async fn answer(&mut self) -> Result<()> {
        let lines = self.push.answer(self.whole.as_ref(), &self.each)?;
        self.say(&lines).await
    }

    async fn say(&mut self, lines: &Lines) -> Result<()> {
        self.to.write_all(lines.as_bytes()).await.or_raise(|| Error::Gone)?;
        self.to.flush().await.or_raise(|| Error::Gone)
    }
}
