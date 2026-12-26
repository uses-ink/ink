use std::fs::File;
use std::os::unix::fs::FileExt as _;

use disk::Draft;
use model::{Path, Place};
use tokio::io::AsyncRead;
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::block_in_place;

use super::sweep::Sweep;
use super::{Heard, Run};
use crate::block::Blocks;
use crate::error::{Error, Result};
use crate::list::{Entry, Kind};
use crate::note::Note;
use crate::token::{Token, Tokens};
use crate::wire::{Index, Reader};

/// The side that puts together what comes.
pub struct Taking<'a, R> {
    run: &'a Run<'a>,
    from: &'a mut Reader<R>,
    tell: UnboundedSender<Heard>,
    tokens: Tokens,
    /// The files that came out wrong once.
    wrong: Vec<usize>,
    /// Whole files that wait to be kept together.
    waiting: Vec<Draft>,
}

type Kept<T> = exn::Result<T, disk::Error>;

impl<'a, R: AsyncRead + Unpin> Taking<'a, R> {
    /// What may follow the place of a file: that it comes from another file, from which, and that it comes at all.
    const BASIS: u16 = 1 << 11;
    const NAMED: u16 = 1 << 12;
    const SENT: u16 = 1 << 15;
    /// Alone, and for the place after the last, a sign of life.
    const ALIVE: u16 = 1 << 13;
    /// How many files are kept together: the disk is asked for that many at once, and each is open until then.
    const TOGETHER: usize = 16;

    pub fn new(run: &'a Run<'a>, from: &'a mut Reader<R>, tell: UnboundedSender<Heard>) -> Self {
        Self { run, from, tell, tokens: Tokens::new(run.terms.squeeze), wrong: Vec::new(), waiting: Vec::new() }
    }

    pub async fn run(mut self) -> Result<()> {
        let taken = self.phases().await;
        // What came whole before a client was cut off is kept too.
        block_in_place(|| self.land());
        taken
    }

    async fn phases(&mut self) -> Result<()> {
        let phases = self.run.phases() + usize::from(self.run.terms.version >= 31);
        let mut done = 0;
        while done < phases {
            match self.from.index().await? {
                Index::Done => {
                    block_in_place(|| self.land());
                    done += 1;
                    self.say(Heard::Done { unread: self.from.unread() })?;
                }
                Index::File(at) => self.file(at).await?,
                Index::Swept => exn::bail!(Error::Strange("what it deleted")),
            }
        }
        Ok(())
    }

    fn say(&self, heard: Heard) -> Result<()> {
        Ok(self.tell.send(heard).map_err(|_| Error::Gone)?)
    }

    async fn file(&mut self, at: usize) -> Result<()> {
        let version = self.run.terms.version;
        let flags = if version < 29 { Self::SENT } else { self.from.short().await? };
        if version == 29 && at == self.run.list.len() && flags == Self::ALIVE {
            return Ok(());
        }
        if flags & Self::BASIS != 0 {
            self.from.byte().await?;
        }
        if flags & Self::NAMED != 0 {
            self.from.text().await?;
        }
        if flags & Self::SENT == 0 || self.run.order.dry {
            return Ok(());
        }
        let entry = self.run.list.get(at).filter(|entry| entry.kind == Kind::File && !entry.twice);
        let entry = entry.ok_or(Error::Strange("a file that is not in the list"))?;
        let Ok(Place::At(path)) = self.run.place(entry) else {
            exn::bail!(Error::Strange("a file ink did not ask for"))
        };
        let blocks = self.run.asked().remove(&at).ok_or(Error::Strange("a file ink did not ask for"))?;
        if Blocks::read(self.from).await? != blocks {
            exn::bail!(Error::Strange("blocks that ink did not name"));
        }
        let mut draft = block_in_place(|| self.run.inbox.draft(&path));
        let whole = self.steps(&path, blocks, &mut draft).await?;
        if whole {
            match draft.and_then(|draft| block_in_place(|| self.keep(draft, entry, &path))) {
                Ok(()) if self.waiting.len() < Self::TOGETHER => {}
                Ok(()) => block_in_place(|| self.land()),
                Err(error) => self.run.tally().refuse(disk::Refusal::of(&error)),
            }
        } else if self.wrong.contains(&at) {
            self.run.tally().refuse(Note::Changed(path));
        } else {
            self.wrong.push(at);
            self.say(Heard::Again(at))?;
        }
        Ok(())
    }

    fn land(&mut self) {
        for kept in Draft::keep_all(std::mem::take(&mut self.waiting)) {
            match kept {
                Ok(()) => self.run.tally().changed = true,
                Err(error) => self.run.tally().refuse(disk::Refusal::of(&error)),
            }
        }
    }

    fn keep(&mut self, mut draft: Draft, entry: &Entry, path: &Path) -> Kept<()> {
        let there = self.run.inbox.find(&Place::At(path.clone()));
        if there.is_ok_and(|there| there.folder) {
            if self.run.order.clears {
                // Then the client is gone, which the next read finds out.
                let _ = self.tell.send(Heard::Cleared(Sweep::new(self.run).folder(entry, path)));
            } else if self.run.empty(path) {
                self.run.inbox.clear(path)?;
            }
        }
        // Whether asked to or not: it is how the next upload sees what is new.
        draft.date(entry.changed)?;
        draft.wait();
        self.waiting.push(draft);
        Ok(())
    }

    /// Takes the steps to a file, and says whether there is no use in having it sent again. They are all read even when
    /// the file is refused halfway, for the next one comes after.
    async fn steps(&mut self, path: &Path, blocks: Blocks, draft: &mut Kept<Draft>) -> Result<bool> {
        let terms = self.run.terms;
        let here = (blocks.count > 0).then(|| block_in_place(|| self.run.inbox.read(path)).ok()).flatten();
        let (mut sum, mut piece, mut end) = (terms.sum.sent(terms.seed), Vec::new(), 0);
        let longest = block_in_place(|| self.run.inbox.longest(path));
        loop {
            match self.tokens.next(self.from, &mut piece).await? {
                Token::Bytes => {}
                // Then all this would do is read the disk, as often as the client likes.
                Token::Block(_) if draft.is_err() && !self.tokens.looks_back() => continue,
                Token::Block(at) => {
                    block_in_place(|| Self::copy(here.as_ref(), blocks, at, &mut piece))?;
                    self.tokens.see(&piece)?;
                }
                Token::End => break,
            }
            sum.add(&piece);
            if let Ok(open) = draft
                && let Err(error) = block_in_place(|| open.write(end, &piece))
            {
                *draft = Err(error);
            }
            end += piece.len() as u64;
            // One that is refused is still read to its end, but it was asked for by a size there is room for.
            if end > longest {
                exn::bail!(Error::Strange("a file that does not end"));
            }
        }
        let theirs = self.from.bytes(terms.sum.length()).await?;
        Ok(draft.is_err() || theirs == sum.end())
    }

    /// Reads a block of the file here. One that was cut short since it was summed up gives what cannot be right, and
    /// so the file is asked for again.
    fn copy(here: Option<&File>, blocks: Blocks, at: u32, piece: &mut Vec<u8>) -> Result<()> {
        let (start, length) = blocks.at(at).ok_or(Error::Strange("a block that is not there"))?;
        piece.clear();
        piece.resize(length, 0);
        if here.is_none_or(|here| here.read_exact_at(piece, start).is_err()) {
            piece.fill(0);
        }
        Ok(())
    }
}
