use std::process::Stdio;

use disk::Tally;
use exn::{OptionExt, ResultExt};
use gix_hash::ObjectId;
use tokio::io::{AsyncRead, AsyncWrite, BufReader};
use tokio::process::Command;
use tokio::task::block_in_place;

use super::Intake;
use super::folder::Folder;
use super::pump::Pump;
use super::steps::Steps;
use crate::error::{Elsewhere, Error, Refusal, Result};
use crate::note::Note;
use crate::repo::{FOLDER, Repo};
use crate::step::Step;

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Intake<R, W> {
    /// Has the pack read, once it is there and it is this one's `turn`, and puts what the commit `new` holds in the
    /// folder.
    pub(super) async fn update<T>(
        &mut self,
        new: ObjectId,
        unpack: impl FnOnce(&Repo, ObjectId, Option<ObjectId>) -> Command,
        turn: impl Future<Output = T>,
    ) -> Result<Tally<Note>> {
        let limit = self.limits.bytes;
        let left = limit.saturating_sub(self.repo.bytes()?);
        let (mut most, mut came) = (Pump::most(left, limit), 0_u64);
        let inbox = &self.inbox;
        // Others write to the same disk meanwhile, and the pack goes there once it is read.
        let admit = |bytes| {
            came = came.saturating_add(bytes);
            if came > inbox.left().or_raise(|| Error::Repo)? {
                exn::bail!(Error::Refused(Refusal::Short));
            }
            most(bytes)
        };
        let mut command = unpack(&self.repo, new, self.repo.tip(FOLDER)?);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).kill_on_drop(true);
        let mut child = command.spawn().or_raise(|| Error::Repo)?;
        let mut to = child.stdin.take().ok_or_raise(|| Error::Repo)?;
        let said = BufReader::new(child.stdout.take().ok_or_raise(|| Error::Repo)?);
        let mut steps = Steps::new(said, self.inbox.most().file_bytes, self.limits.wait);
        let pump = self.pump();
        // It knows where the pack ends, which this side does not: then it says the first step.
        let first = tokio::select! {
            step = steps.first() => Some(step?),
            passed = pump.pass(&mut self.from, &mut to, admit) => {
                passed?;
                None
            }
        };
        let _turn = turn.await;
        // This tells it to go on.
        drop(to);
        let mut step = match first {
            Some(step) => step,
            None => steps.next().await?,
        };
        if matches!(step, Step::Whole) {
            step = steps.next().await?;
        }
        // Before anything of it is in the folder: the index is there now too.
        Pump::most(left, limit)(self.repo.brought()?)?;
        let mut folder = Folder::new(&self.inbox, self.limits.notes);
        loop {
            match step {
                Step::End => break,
                Step::Whole => {}
                Step::Refused { why, from } => {
                    self.short = why == Refusal::Short;
                    return Err(match from {
                        None => exn::Exn::new(Error::Refused(why)),
                        Some(from) => exn::Exn::new(Elsewhere(from)).raise(why.into()),
                    });
                }
                Step::Gone { name } => block_in_place(|| folder.gone(&name)),
                Step::Left { name, why } => folder.left(name, why),
                Step::File { name, bytes } => {
                    let bytes = steps.bytes(bytes).await?;
                    block_in_place(|| folder.file(name, &bytes));
                }
            }
            step = steps.next().await?;
        }
        block_in_place(|| folder.land());
        block_in_place(|| self.keep(new, left, &mut folder))?;
        self.lost = folder.lost;
        Ok(folder.tally)
    }

    /// Keeps what the next push is compared with: what this one was, of so many bytes at `most`, unless something that went
    /// is stuck in the `folder`, or its writer is out by now. Then the next one deletes it again, and brings again what came
    /// now.
    fn keep(&self, new: ObjectId, most: u64, folder: &mut Folder<'_>) -> Result<()> {
        let fresh = self.repo.settle(most)?;
        // The next push sends only what is not in this one, so what it says is there has to outlast it; and whatever
        // became of this one is told.
        self.inbox.settle().or_raise(|| Error::Repo)?;
        if folder.stuck {
            return Repo::discard(&fresh.came);
        }
        match self.inbox.takes() {
            Ok(still) => self.repo.point(FOLDER, Some(new), &still)?,
            Err(error) => {
                folder.refuse(&error);
                return Repo::discard(&fresh.came);
            }
        }
        Repo::discard(&fresh.before)
    }
}
