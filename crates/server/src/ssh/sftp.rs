mod attributes;
mod calls;
mod changes;
mod names;
mod open;

use std::collections::BTreeMap;
use std::sync::Arc;

use disk::{Error, Found, Inbox, Refusal};
use model::{Path, Place, Why};
use russh_sftp::protocol::{File, Handle, Name, SftpHandle, SftpString, Status, StatusCode};
use russh_sftp::server::StatusReply;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, watch};

use crate::press::{Desk, Press};
use attributes::Attributes;
pub use changes::{Changes, Note};
use open::Open;

/// A writer's folder over sftp, which scp and sshfs speak too.
pub struct Sftp {
    press: Arc<Press>,
    whose: model::Handle,
    inbox: Arc<Inbox>,
    /// How many more files the writer may have open, over all their sessions.
    room: Arc<Semaphore>,
    /// How many that is when none is.
    most: usize,
    open: BTreeMap<u32, (Open, OwnedSemaphorePermit)>,
    next: u32,
    told: watch::Sender<Changes>,
    /// The connection, for the log: the session runs in a task that is not of it.
    visit: tracing::Span,
}

type Reply<T> = Result<T, StatusReply>;

impl Sftp {
    /// The most bytes read at once; with its header it fits the packets clients take.
    const READ: u32 = 255 << 10;
    /// The names sent at once of a folder being listed.
    const NAMES: usize = 100;

    /// A session on a writer's folder, of which `most` files may be open, and which says through `told` what it changes. That ends when the session does.
    pub fn new(press: &Arc<Press>, desk: &Desk, most: usize, told: watch::Sender<Changes>) -> Self {
        let (inbox, room) = (Arc::clone(&desk.inbox), Arc::clone(&desk.open));
        let (press, whose) = (Arc::clone(press), desk.handle.clone());
        Self { press, whose, inbox, room, most, open: BTreeMap::new(), next: 0, told, visit: tracing::Span::current() }
    }

    /// Runs work on the disk where it holds up no other session.
    fn work<T>(work: impl FnOnce() -> T) -> T {
        tokio::task::block_in_place(work)
    }

    fn place(text: &SftpString) -> Reply<Place> {
        let text = text.to_str().map_err(|_| StatusCode::Failure.with_message("the name is not UTF-8"))?;
        Place::typed(text).map_err(|error| StatusCode::Failure.with_message(error.to_string()))
    }

    /// The path of something in the folder, which the folder itself is not.
    fn path(text: &SftpString) -> Reply<Path> {
        match Self::place(text)? {
            Place::At(path) => Ok(path),
            Place::Root => Err(StatusCode::PermissionDenied.with_message("that is your whole folder")),
        }
    }

    fn number(handle: &SftpHandle) -> Reply<u32> {
        let number = <[u8; 4]>::try_from(handle.as_bytes()).map(u32::from_be_bytes);
        number.map_err(|_| StatusCode::Failure.with_message("no such handle"))
    }

    fn opened(&mut self, handle: &SftpHandle) -> Reply<&mut Open> {
        let open = self.open.get_mut(&Self::number(handle)?).map(|(open, _)| open);
        open.ok_or_else(|| StatusCode::Failure.with_message("no such handle"))
    }

    /// Room for one more file, to be had before it is opened.
    fn seat(&self) -> Reply<OwnedSemaphorePermit> {
        let seat = Arc::clone(&self.room).try_acquire_owned();
        seat.map_err(|_| StatusCode::Failure.with_message("too many files open"))
    }

    fn hold(&mut self, id: u32, open: Open, seat: OwnedSemaphorePermit) -> Reply<Handle> {
        // Numbers are used once, so a handle that was closed never means another file.
        let number = self.next;
        self.next = self.next.checked_add(1).ok_or(StatusCode::Failure)?;
        self.open.insert(number, (open, seat));
        self.counted();
        Ok(Handle { id, handle: SftpHandle::from(&number.to_be_bytes()) })
    }

    fn tell(&self, change: impl FnOnce(&mut Changes)) {
        self.told.send_modify(change);
        self.counted();
    }

    /// Says how many files are open for writing, when that is another number than before.
    fn counted(&self) {
        let writing = self.open.values().filter(|(open, _)| matches!(open, Open::Write { .. })).count();
        self.told.send_if_modified(|changes| std::mem::replace(&mut changes.writing, writing) != writing);
    }

    /// The answer to a write into a file not whole yet.
    fn written(&self, id: u32, done: exn::Result<(), Error>) -> Reply<Status> {
        done.map_err(|error| self.refuse(&error))?;
        self.tell(|changes| changes.writes += 1);
        Ok(Self::fine(id))
    }

    /// The answer to a change of the folder: whether it happened is told to the session too.
    fn changed(&self, id: u32, done: exn::Result<(), Error>) -> Reply<Status> {
        // Nobody hears that it is done before its name is on the disk.
        match done.and_then(|()| Self::work(|| self.inbox.settle())) {
            Ok(()) => {
                self.tell(|changes| changes.count += 1);
                Ok(Self::fine(id))
            }
            Err(error) => Err(self.refuse(&error)),
        }
    }

    fn refuse(&self, error: &exn::Exn<Error>) -> StatusReply {
        let why = Refusal::of(error);
        self.tell(|changes| changes.tally.refuse(why));
        self.says(error)
    }

    /// What sftp says of an error.
    fn says(&self, error: &exn::Exn<Error>) -> StatusReply {
        let code = match **error {
            Error::Missing { .. } => StatusCode::NoSuchFile,
            _ => StatusCode::Failure,
        };
        self.visit.in_scope(|| tracing::debug!(error = %Why::of(error), "sftp refused something"));
        code.with_message(error.to_string())
    }

    fn fine(id: u32) -> Status {
        Status { id, status_code: StatusCode::Ok, error_message: "Ok".into(), language_tag: "en-US".into() }
    }

    fn named(id: u32, names: Vec<(String, Found)>) -> Name {
        Name { id, files: names.into_iter().map(|(name, found)| File::new(name, Attributes::of(&found))).collect() }
    }
}

/// A session may end in the middle of a file: hung up, or sent something that is no sftp.
impl Drop for Sftp {
    fn drop(&mut self) {
        for draft in self.open.values().filter_map(|(open, _)| open.draft()) {
            self.tell(|changes| changes.tally.refuse(Note::Cut(draft.path().clone())));
        }
    }
}
