mod asking;
mod here;
mod sweep;
mod taking;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use disk::{Found, Inbox, Tally};
use model::{Path, PathError, Place};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc::unbounded_channel;
use tokio::task::block_in_place;

use crate::block::Blocks;
use crate::error::Result;
use crate::list::Entry;
use crate::note::Note;
use crate::order::Order;
use crate::rule::Rules;
use crate::target::Target;
use crate::terms::Terms;
use crate::wire::{Reader, Writer};
use asking::Asking;
use sweep::Gone;
use taking::Taking;

/// An upload whose list is known.
///
/// One side asks for files and tells what is here of them, the other takes what comes. Both go on at once, for a
/// client sends files while it still reads what is asked, and only the first writes to it.
pub struct Run<'a> {
    inbox: &'a Arc<Inbox>,
    order: &'a Order,
    terms: Terms,
    rules: Rules,
    list: Vec<Entry>,
    target: Target,
    tally: &'a Mutex<Tally<Note>>,
    /// The files that were asked for and are not here yet, and how what is here of each was cut.
    asked: Mutex<BTreeMap<usize, Blocks>>,
    /// What was here when the upload began, if any of it may be deleted. Only that is: what another session has
    /// put here since is nothing this client could know of.
    before: BTreeMap<Path, Found>,
}

/// What the side that takes files tells the one that asks.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Heard {
    /// The client is done with a phase, and by now could read all of its files or not.
    Done { unread: bool },
    /// The file at this place came out wrong, so it is to be sent once more.
    Again(usize),
    /// This made way for a file.
    Cleared(Vec<Gone>),
}

impl<'a> Run<'a> {
    pub fn new(
        inbox: &'a Arc<Inbox>,
        order: &'a Order,
        terms: Terms,
        rules: Rules,
        list: Vec<Entry>,
        target: Target,
        tally: &'a Mutex<Tally<Note>>,
    ) -> Self {
        let before = if order.clears { block_in_place(|| inbox.all()) } else { Ok(BTreeMap::new()) };
        // Then nothing is known to have been here, and so nothing is deleted.
        let before = before.unwrap_or_else(|error| {
            lock(tally).refuse(disk::Refusal::of(&error));
            BTreeMap::new()
        });
        Self { inbox, order, terms, rules, list, target, tally, asked: Mutex::default(), before }
    }

    /// Takes every file there is to take.
    pub async fn go<R, W>(&self, from: &mut Reader<R>, to: &mut Writer<W>) -> Result<()>
    where
        R: AsyncRead + Unpin,
        W: AsyncWrite + Unpin,
    {
        let (tell, heard) = unbounded_channel();
        let unread = from.unread();
        let asking = Asking::new(self, to, heard, unread).run();
        let taking = Taking::new(self, from, tell).run();
        tokio::try_join!(asking, taking).map(|_| ())
    }

    /// How many phases a client counts before it says goodbye.
    fn phases(&self) -> usize {
        if self.terms.version < 29 { 2 } else { 3 }
    }

    fn tally(&self) -> MutexGuard<'_, Tally<Note>> {
        lock(self.tally)
    }

    fn asked(&self) -> MutexGuard<'_, BTreeMap<usize, Blocks>> {
        lock(&self.asked)
    }

    /// Says why something is not taken, by its name in the list.
    fn refuse(&self, entry: &Entry, why: PathError) {
        let name = String::from_utf8_lossy(&entry.name).into_owned();
        self.tally().refuse(disk::Refusal::Name { name, why });
    }

    /// Whether it is a folder that holds nothing, which makes way for a file whoever asks.
    fn empty(&self, path: &Path) -> bool {
        self.inbox.list(&Place::At(path.clone())).is_ok_and(|held| held.is_empty())
    }

    fn place(&self, entry: &Entry) -> std::result::Result<Place, PathError> {
        self.target.place(entry)
    }
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}
