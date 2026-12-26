use std::sync::{Arc, Mutex, PoisonError};

use disk::{Inbox, Tally};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::task::block_in_place;

use crate::error::{Error, Result};
use crate::list;
use crate::note::Note;
use crate::order::{Asked, Order};
use crate::rule::Rules;
use crate::run::Run;
use crate::target::Target;
use crate::terms::Terms;
use crate::wire::{Reader, Writer};

/// One upload over rsync, from the words the client typed to the last file.
pub struct Intake<R, W> {
    inbox: Arc<Inbox>,
    words: Vec<String>,
    seed: i32,
    said: usize,
    from: Reader<R>,
    to: Writer<W>,
    tally: Mutex<Tally<Note>>,
    dry: bool,
}

/// What came of one upload.
#[derive(Debug)]
pub struct Outcome {
    /// What changed, and what there is to say about it.
    pub tally: Tally<Note>,
    /// How it ended.
    pub ended: Result<()>,
    /// Whether the client was told of all that already.
    pub told: bool,
    /// Whether it only asked what would happen.
    pub dry: bool,
}

/// What one upload may take of ink's memory, beside a piece of a file at a time.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The most bytes a client may say before its files: its words, its rules and its list.
    pub said: usize,
    /// The most notes on what came of it.
    pub notes: usize,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> Intake<R, W> {
    /// Takes what a client sends that runs `rsync` with these `words` here. The `seed` should be hard to guess.
    pub fn new(inbox: Arc<Inbox>, words: Vec<String>, seed: u32, limits: Limits, from: R, to: W) -> Self {
        // Zero would mean no seed at all.
        let seed = (seed >> 1).max(1).cast_signed();
        let tally = Mutex::new(Tally::new(limits.notes));
        let (said, from, to) = (limits.said, Reader::new(from, limits.said), Writer::new(to));
        Self { inbox, words, seed, said, from, to, tally, dry: false }
    }

    /// Takes everything there is, and says what came of it. What was kept before an error stays.
    pub async fn run(mut self) -> Outcome {
        let ended = self.take().await;
        let tally = self.tally.into_inner().unwrap_or_else(PoisonError::into_inner);
        let told = match &ended {
            // It may not be there to read it.
            Err(error) if !matches!(**error, Error::Gone | Error::Stopped) => {
                self.to.last(&format!("{tally}{error}\n"), error.code()).await.unwrap_or(false)
            }
            _ => false,
        };
        Outcome { tally, ended, told, dry: self.dry }
    }

    async fn take(&mut self) -> Result<()> {
        let order = match Order::read(&self.words)? {
            Asked::Order(order) => order,
            Asked::Later => {
                self.later().await?;
                match Order::read(&self.words)? {
                    Asked::Order(order) => order,
                    Asked::Later => exn::bail!(Error::Strange("no place to send to")),
                }
            }
        };
        self.dry = order.dry;
        let terms = Terms::agree(&order, self.seed, &mut self.from, &mut self.to).await?;
        let mut rules = Rules::new(self.said);
        if order.ruled(terms.version) {
            rules = rules.read(&mut self.from, terms.version, order.delete).await?;
        }
        let list = list::read(&order, &terms, self.inbox.most().files, &mut self.from).await?;
        self.from.listed();
        let target = block_in_place(|| Target::read(&order.to, &list, &self.inbox))?;
        if let Some(folder) = target.wrapped(&list, &self.inbox).filter(|_| !order.dry) {
            self.tally.lock().unwrap_or_else(PoisonError::into_inner).note(Note::Wrapped(folder));
        }
        let run = Run::new(&self.inbox, &order, terms, rules, list, target, &self.tally);
        run.go(&mut self.from, &mut self.to).await
    }

    /// Reads the words no shell was to see, each ended by a zero, and one more at the end.
    async fn later(&mut self) -> Result<()> {
        let (mut word, mut words) = (Vec::new(), Vec::new());
        loop {
            match self.from.byte().await? {
                0 if word.is_empty() => break,
                0 => {
                    let word = String::from_utf8(std::mem::take(&mut word));
                    words.push(word.map_err(|_| Error::Strange("words that are not UTF-8"))?);
                }
                byte => word.push(byte),
            }
        }
        // The first is the name of the program.
        self.words.extend(words.into_iter().skip(1));
        Ok(())
    }
}
