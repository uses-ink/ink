use std::os::unix::fs::FileExt as _;
use std::sync::Arc;
use std::time::SystemTime;
use std::vec::IntoIter;

use disk::{Draft, Error, Found, Inbox};
use exn::ResultExt;
use model::{Path, Place};
use russh_sftp::protocol::{OpenFlags, StatusCode};

use russh_sftp::server::StatusReply;

use super::Reply;

/// What a handle of an sftp session stands for.
pub enum Open {
    /// A file being read.
    Read {
        /// What it is.
        file: std::fs::File,
        /// Where.
        path: Path,
    },
    /// A file being written.
    Write {
        /// What there is of it.
        draft: Draft,
        /// Whether every write goes at the end.
        append: bool,
        /// Whether it was deleted since, so that closing it keeps nothing. It can still be written and read, as a file
        /// can that is deleted while open.
        gone: bool,
    },
    /// The names of a folder not yet sent.
    List(IntoIter<(String, Found)>),
    /// A file that was not taken, and why. Clients send more of it before they hear so, and some show only the last answer.
    Lost(Error),
}

impl Open {
    /// Opens a file as `flags` say.
    pub fn file(inbox: &Arc<Inbox>, path: &Path, flags: OpenFlags) -> exn::Result<Self, Error> {
        if !flags.intersects(OpenFlags::WRITE | OpenFlags::APPEND) {
            return inbox.read(path).map(|file| Self::Read { file, path: path.clone() });
        }
        let there = match inbox.find(&Place::At(path.clone())) {
            Err(error) if !matches!(*error, Error::Missing { .. }) => return Err(error),
            there => there.ok(),
        };
        match there {
            Some(found) if found.folder => exn::bail!(Error::Folder { path: path.as_str().into() }),
            Some(_) if flags.contains(OpenFlags::EXCLUDE) => exn::bail!(Error::Exists { path: path.as_str().into() }),
            None if !flags.contains(OpenFlags::CREATE) => exn::bail!(Error::Missing { path: path.as_str().into() }),
            _ => {}
        }
        let mut draft = inbox.draft(path)?;
        if there.is_some() && !flags.contains(OpenFlags::TRUNCATE) {
            draft.load()?;
        }
        Ok(Self::Write { draft, append: flags.contains(OpenFlags::APPEND), gone: false })
    }

    /// The file it is writing, if it is writing one that has a name still.
    pub fn draft(&self) -> Option<&Draft> {
        match self {
            Self::Write { draft, gone: false, .. } => Some(draft),
            _ => None,
        }
    }

    pub fn read(&self, offset: u64, len: u32) -> Reply<exn::Result<Vec<u8>, Error>> {
        let mut bytes = vec![0; len as usize];
        let read = match self {
            Self::Read { file, path } => file.read_at(&mut bytes, offset).or_raise(|| Self::unread(path)),
            Self::Write { draft, .. } => draft.read(offset, &mut bytes),
            Self::Lost(why) => return Err(Self::lost(why)),
            Self::List(_) => return Err(StatusCode::Failure.into()),
        };
        Ok(read.map(|read| {
            bytes.truncate(read);
            bytes
        }))
    }

    fn unread(path: &Path) -> Error {
        Error::Read { path: path.as_str().into() }
    }

    /// Writes to a file being written; one there is no more room for is given up.
    pub fn write(&mut self, offset: u64, bytes: &[u8]) -> Reply<exn::Result<(), Error>> {
        self.change(|draft, append| draft.write(if append { draft.found().bytes } else { offset }, bytes))
    }

    pub fn resize(&mut self, bytes: u64) -> Reply<exn::Result<(), Error>> {
        self.change(|draft, _| draft.resize(bytes))
    }

    /// Says when a file being written last changed. For another there is nothing to keep it by.
    pub fn date(&self, changed: SystemTime) -> exn::Result<(), Error> {
        if let Self::Write { draft, .. } = self { draft.date(changed) } else { Ok(()) }
    }

    pub fn found(&self) -> Reply<exn::Result<Found, Error>> {
        Ok(match self {
            Self::Read { file, path } => file.metadata().or_raise(|| Self::unread(path)).map(|found| Found {
                folder: false,
                bytes: found.len(),
                changed: found.modified().ok(),
            }),
            Self::Write { draft, .. } => Ok(draft.found()),
            Self::List(_) => Ok(Found { folder: true, bytes: 0, changed: None }),
            Self::Lost(why) => return Err(Self::lost(why)),
        })
    }

    fn change(
        &mut self,
        change: impl FnOnce(&mut Draft, bool) -> exn::Result<(), Error>,
    ) -> Reply<exn::Result<(), Error>> {
        let (draft, append) = match self {
            Self::Write { draft, append, .. } => (draft, *append),
            Self::Lost(why) => return Err(Self::lost(why)),
            Self::Read { .. } | Self::List(_) => return Err(StatusCode::Failure.into()),
        };
        let done = change(draft, append);
        if let Err(error) = &done {
            *self = Self::Lost(Error::clone(error));
        }
        Ok(done)
    }

    /// The answer to whatever else is asked of a file that was not taken.
    pub fn lost(why: &Error) -> StatusReply {
        StatusCode::Failure.with_message(why.to_string())
    }
}
