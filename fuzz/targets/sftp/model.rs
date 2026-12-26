//! What the calls of a session do to a folder, told from whether each was done or refused.

use std::collections::BTreeMap;
use std::path::Path;

use disk::Inbox;
use model::Place;

use super::plain::Plain;
use super::{Name, Op, ROOM};

#[path = "moves.rs"]
mod moves;

/// What came back to one call.
pub enum Answer {
    Done,
    Refused,
    Handle(u32),
    Bytes(Vec<u8>),
    Other,
}

impl Answer {
    pub fn read(packet: &[u8]) -> Self {
        let word = |at: usize| u32::from_be_bytes(packet[at..at + 4].try_into().unwrap());
        match packet[0] {
            101 if word(5) == 0 => Self::Done,
            101 => Self::Refused,
            102 => Self::Handle(u32::from_be_bytes(packet[9..13].try_into().unwrap())),
            103 => Self::Bytes(packet[9..9 + word(5) as usize].to_vec()),
            _ => Self::Other,
        }
    }
}

enum Open {
    Write {
        path: String,
        bytes: Vec<u8>,
        append: bool,
        /// Whether it has no name any more, so that closing it keeps nothing.
        gone: bool,
        /// Whether a call that was refused may have given it up.
        unsure: bool,
    },
    Read,
    List,
    /// One that was given up.
    Lost,
}

pub struct Model {
    folder: Plain,
    open: BTreeMap<u32, Open>,
    /// Paths of which the answers do not say what is there.
    unsure: Vec<String>,
}

/// The path a name of a call stands for; `None` for the folder itself, or no name at all.
fn path(name: &Name) -> Option<String> {
    match Place::typed(str::from_utf8(name.bytes()).ok()?) {
        Ok(Place::At(path)) => Some(path.to_string()),
        _ => None,
    }
}

impl Model {
    pub fn new(folder: Plain) -> Self {
        Self { folder, open: BTreeMap::new(), unsure: Vec::new() }
    }

    fn writes(&self, name: &str) -> bool {
        self.open.values().any(|open| matches!(open, Open::Write { path, gone: false, .. } if path == name))
    }

    fn drafts(&mut self, name: &str) -> impl Iterator<Item = &mut Open> {
        self.open.values_mut().filter(move |open| matches!(open, Open::Write { path, gone: false, .. } if path == name))
    }

    /// What is being written under this name has none from now on.
    fn forget(&mut self, name: &str) {
        for open in self.drafts(name) {
            if let Open::Write { gone, .. } = open {
                *gone = true;
            }
        }
    }

    pub fn take(&mut self, op: &Op, answer: &Answer) {
        let done = matches!(answer, Answer::Done);
        match (op, answer) {
            (Op::Open(name, flags), Answer::Handle(number)) => {
                let name = path(name).unwrap();
                let open = self.opened(&name, *flags);
                self.open.insert(*number, open);
            }
            (Op::Opendir(_), Answer::Handle(number)) => {
                self.open.insert(*number, Open::List);
            }
            (Op::Close(number), _) => self.close(u32::from(number % 8), done),
            (Op::Read(number, at, _), Answer::Bytes(read)) => {
                if let Some(Open::Write { bytes, unsure: false, .. }) = self.open.get(&u32::from(number % 8)) {
                    let at = usize::try_from(*at).unwrap();
                    assert_eq!(bytes.get(at..at + read.len()), Some(&read[..]), "read other bytes");
                }
            }
            (Op::Write(number, at, new), _) => match self.open.get_mut(&u32::from(number % 8)) {
                Some(Open::Write { bytes, append, .. }) if done => {
                    let at = if *append { bytes.len() } else { usize::from(*at) };
                    // Nothing written makes nothing longer.
                    if !new.is_empty() {
                        bytes.resize(bytes.len().max(at + new.len()), 0);
                        bytes[at..at + new.len()].copy_from_slice(new);
                    }
                }
                Some(open @ Open::Write { .. }) => *open = Open::Lost,
                _ => assert!(!done, "wrote to what is not open for that"),
            },
            (Op::Fsetstat(number, Some(length)), _) => match self.open.get_mut(&u32::from(number % 8)) {
                Some(Open::Write { bytes, .. }) if done => bytes.resize(usize::from(*length), 0),
                Some(open @ Open::Write { .. }) => *open = Open::Lost,
                _ => assert!(!done, "cut what is not open for that"),
            },
            (Op::Setstat(name, Some(length)), _) => self.cut(path(name), usize::from(*length), done),
            (Op::Remove(name), Answer::Done) => {
                let name = path(name).unwrap();
                let written = self.writes(&name);
                assert!(!self.folder.is_folder(&name), "removed a folder as a file");
                assert!(self.folder.0.remove(&name).is_some() || written, "removed what is not there");
                self.forget(&name);
            }
            (Op::Mkdir(name), Answer::Done) => {
                let name = path(name).unwrap();
                assert!(self.folder.placed(&name) && !self.folder.0.contains_key(&name), "made {name}");
                self.folder.0.insert(name, None);
            }
            (Op::Rmdir(name), Answer::Done) => {
                let name = path(name).unwrap();
                assert!(self.folder.is_folder(&name), "removed {name} as a folder");
                assert_eq!(self.folder.inside(&name).next(), None, "removed a folder with something in it");
                let under = format!("{name}/");
                let coming = self.open.values();
                let coming =
                    coming.filter(|o| matches!(o, Open::Write { path, gone: false, .. } if path.starts_with(&under)));
                assert_eq!(coming.count(), 0, "removed a folder something is on its way to");
                self.folder.0.remove(&name);
            }
            (Op::Rename(from, to), Answer::Done) => self.rename(&path(from).unwrap(), &path(to).unwrap(), false),
            (Op::Posix(from, to), Answer::Done) => self.rename(&path(from).unwrap(), &path(to).unwrap(), true),
            _ => {}
        }
    }

    fn opened(&self, name: &str, flags: u8) -> Open {
        let writes = flags & (2 | 4) != 0;
        let draft = self.open.values().find_map(|open| match open {
            Open::Write { path, gone: false, .. } if path == name => Some(()),
            _ => None,
        });
        if !writes {
            assert!(draft.is_some() || self.folder.file(name).is_some(), "opened {name}, which is not there");
            return Open::Read;
        }
        let there = self.folder.file(name);
        assert!(!self.folder.is_folder(name), "opened a folder to write");
        assert!(there.is_none() || flags & 0x20 == 0, "opened what is there as new");
        assert!(there.is_some() || flags & 8 != 0, "made a file that was not to be made");
        let bytes = there.filter(|_| flags & 0x10 == 0).cloned().unwrap_or_default();
        Open::Write { path: name.to_owned(), bytes, append: flags & 4 != 0, gone: false, unsure: false }
    }

    fn close(&mut self, number: u32, done: bool) {
        match self.open.remove(&number) {
            Some(Open::Write { path, bytes, gone: false, unsure, .. }) if done => {
                if unsure {
                    self.unsure.push(path);
                    return;
                }
                assert!(!self.folder.is_folder(&path), "a file took the place of a folder");
                // What a close keeps has passed the room already, but for the folders above it.
                assert!(self.folder.parents(&path, ROOM, usize::from(self.folder.file(&path).is_none())), "{path}");
                self.folder.0.insert(path, Some(bytes));
            }
            Some(Open::Lost) | None => assert!(!done, "closed what is not open"),
            Some(_) => {}
        }
    }

    pub fn check(mut self, folder: &Path, inbox: &Inbox) {
        let mut real = Plain::read(folder);
        real.counted(inbox);
        for path in &self.unsure {
            real.0.remove(path);
            self.folder.0.remove(path);
        }
        assert_eq!(real, self.folder, "the folder is not what the answers say");
    }
}
