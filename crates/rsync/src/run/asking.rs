use disk::Error as Kept;
use model::{Path, Place, Size};
use tokio::io::AsyncWrite;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::block_in_place;

use super::sweep::{Gone, Sweep};
use super::{Heard, Run};
use crate::error::{Error, Result};
use crate::list::{Entry, Kind};
use crate::note::Note;
use crate::wire::{Index, Tag, Writer};

/// The side that goes over the list and asks for what is not here.
pub struct Asking<'a, W> {
    run: &'a Run<'a>,
    to: &'a mut Writer<W>,
    heard: UnboundedReceiver<Heard>,
    /// How many phases are done.
    done: usize,
    /// How many files and folders were deleted.
    gone: (u32, u32),
    /// Whether the client could not read all of its files.
    unread: bool,
}

impl<'a, W: AsyncWrite + Unpin> Asking<'a, W> {
    /// What is said of a file that is asked for: that it is to be sent, and is not here yet.
    const SEND: u16 = 1 << 15;
    const NEW: u16 = 1 << 13;

    pub fn new(run: &'a Run<'a>, to: &'a mut Writer<W>, heard: UnboundedReceiver<Heard>, unread: bool) -> Self {
        Self { run, to, heard, done: 0, gone: (0, 0), unread }
    }

    pub async fn run(mut self) -> Result<()> {
        let (version, phases) = (self.run.terms.version, self.run.phases());
        let delete = self.run.order.delete;
        if delete.is_some_and(|delete| delete.first) {
            self.sweep().await?;
        }
        for at in 0..self.run.list.len() {
            self.ask(at, false).await?;
        }
        self.end().await?;
        self.wait(1).await?;
        self.to.index(Index::Done).await?;
        if version >= 29 {
            self.to.index(Index::Done).await?;
        }
        self.to.flush().await?;
        self.wait(phases).await?;
        // Only now, unless asked for: an upload that is cut off then deletes nothing.
        if delete.is_some_and(|delete| !delete.first) {
            self.sweep().await?;
        }
        if version >= 31 {
            if delete.is_some() {
                let (files, folders) = self.gone;
                self.to.index(Index::Swept).await?;
                for count in [files, folders, 0, 0, 0] {
                    self.to.small(count).await?;
                }
            }
            self.end().await?;
            self.wait(phases + 1).await?;
        }
        self.end().await
    }

    async fn end(&mut self) -> Result<()> {
        self.to.index(Index::Done).await?;
        self.to.flush().await
    }

    /// Waits until so many phases are done, asking again for what came out wrong.
    async fn wait(&mut self, phases: usize) -> Result<()> {
        while self.done < phases {
            match self.heard.recv().await {
                Some(Heard::Done { unread }) => {
                    self.done += 1;
                    self.unread = unread;
                }
                Some(Heard::Cleared(gone)) => self.tell(gone).await?,
                Some(Heard::Again(at)) => {
                    self.ask(at, true).await?;
                    self.to.flush().await?;
                }
                None => exn::bail!(Error::Gone),
            }
        }
        Ok(())
    }

    async fn sweep(&mut self) -> Result<()> {
        if self.unread && !self.run.order.delete.is_some_and(|delete| delete.anyway) {
            self.run.tally().refuse(Note::Unread);
            return Ok(());
        }
        let gone = block_in_place(|| Sweep::new(self.run).all());
        self.tell(gone).await
    }

    /// Counts what was deleted and tells the client, for `-v`.
    async fn tell(&mut self, all: Vec<Gone>) -> Result<()> {
        for Gone { mut name, folder } in all {
            if folder {
                self.gone.1 += 1;
                name.push(0);
            } else {
                self.gone.0 += 1;
            }
            if self.run.terms.version >= 29 {
                self.to.say(Tag::Deleted, &name).await?;
            }
        }
        Ok(())
    }

    async fn ask(&mut self, at: usize, again: bool) -> Result<()> {
        let run = self.run;
        let Some(entry) = run.list.get(at).filter(|entry| !entry.twice) else { return Ok(()) };
        let place = match run.place(entry) {
            Ok(place) => place,
            Err(why) => {
                run.refuse(entry, why);
                return Ok(());
            }
        };
        match (entry.kind, place) {
            (Kind::Folder, Place::At(path)) if !run.order.dry => self.folder(&path),
            (Kind::File, Place::At(path)) => return self.file(at, entry, &path, again).await,
            (Kind::Link, Place::At(path)) => run.tally().note(Note::Link(path)),
            (Kind::Other, Place::At(path)) => run.tally().note(Note::Other(path)),
            _ => {}
        }
        Ok(())
    }

    fn folder(&self, path: &Path) {
        let (inbox, skip) = (self.run.inbox, self.run.order.skip);
        let made = block_in_place(|| match inbox.find(&Place::At(path.clone())) {
            Ok(found) if found.folder || skip.here => Ok(()),
            Err(_) if skip.new => Ok(()),
            Ok(_) => inbox.remove(path).and_then(|()| inbox.folders(path)),
            Err(_) => inbox.folders(path),
        });
        if let Err(error) = made {
            self.run.tally().refuse(disk::Refusal::of(&error));
        }
    }

    async fn file(&mut self, at: usize, entry: &Entry, path: &Path, again: bool) -> Result<()> {
        let run = self.run;
        let (order, limit) = (run.order, block_in_place(|| run.inbox.longest(path)));
        let mut found = block_in_place(|| run.inbox.find(&Place::At(path.clone()))).ok();
        let skipped =
            found.map_or(order.skip.new, |found| order.skip.here || order.skip.older && Run::newer(found, entry));
        if skipped && !again {
            return Ok(());
        }
        if entry.bytes > limit {
            run.tally().refuse(Kept::Big { path: path.as_str().into(), limit: Size(limit) });
            return Ok(());
        }
        // It makes way once the file is here, and not before: this upload may be cut off.
        let clears = || order.clears || block_in_place(|| run.empty(path));
        if found.take_if(|found| found.folder).is_some() && !clears() {
            run.tally().refuse(Kept::Folder { path: path.as_str().into() });
            return Ok(());
        }
        if !again && found.is_some_and(|found| block_in_place(|| run.same(found, entry, path))) {
            return Ok(());
        }
        let kept = found.filter(|_| !order.whole && !order.dry);
        let (blocks, sums) = kept.and_then(|_| block_in_place(|| run.sums(path, again))).unwrap_or_default();
        run.asked().insert(at, blocks);
        self.to.index(Index::File(at)).await?;
        if run.terms.version >= 29 {
            self.to.short(if found.is_some() { Self::SEND } else { Self::SEND | Self::NEW }).await?;
        }
        if order.dry {
            return Ok(());
        }
        blocks.write(self.to).await?;
        self.to.bytes(&sums).await
    }
}
