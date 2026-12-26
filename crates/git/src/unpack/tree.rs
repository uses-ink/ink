use gix_hash::ObjectId;
use gix_object::tree::EntryKind;
use gix_object::{CommitRefIter, Kind as Object, TreeRefIter};

use super::objects::Objects;
use crate::HASH;
use crate::error::{Error, Refusal, Result};

/// All that a commit holds, folders aside: git knows them by what is in them.
#[derive(Debug)]
pub struct Tree {
    pub entries: Vec<Entry>,
}

/// One thing in a commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its name from the top.
    pub name: Vec<u8>,
    pub kind: Kind,
    pub id: ObjectId,
}

/// What it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File {
        bytes: u64,
    },
    Link,
    /// A commit of another repository.
    Module,
}

impl Tree {
    /// Reads what a commit holds: no more than `most` files and folders, for a few small trees that hold each other
    /// can stand for any number of them.
    pub fn read(objects: &Objects, commit: ObjectId, most: usize) -> Result<Self> {
        let Some((kind, _)) = objects.header(commit)? else { exn::bail!(Objects::missing(commit)) };
        if kind != Object::Commit {
            exn::bail!(Error::Refused(Refusal::Kind { found: kind }));
        }
        let top = objects.find(commit, Object::Commit)?;
        let top = CommitRefIter::from_bytes(&top, HASH).tree_id().map_err(broken(commit))?;
        let (mut entries, mut left, mut count) = (Vec::new(), vec![(Vec::new(), top)], 0);
        while let Some((folder, id)) = left.pop() {
            let tree = objects.find(id, Object::Tree)?;
            for entry in TreeRefIter::from_bytes(&tree, HASH) {
                let entry = entry.map_err(broken(id))?;
                let inside = entry.oid.to_owned();
                let mut name = Vec::clone(&folder);
                name.extend_from_slice(entry.filename);
                count += 1;
                if count > most {
                    exn::bail!(Error::Refused(Refusal::Many { limit: most }));
                }
                let kind = match entry.mode.kind() {
                    EntryKind::Tree => {
                        name.push(b'/');
                        left.push((name, inside));
                        continue;
                    }
                    EntryKind::Blob | EntryKind::BlobExecutable => {
                        let (found, bytes) = objects.header(inside)?.ok_or_else(|| Objects::missing(inside))?;
                        if found != Object::Blob {
                            exn::bail!(Error::Refused(Refusal::Broken { id: inside }));
                        }
                        Kind::File { bytes }
                    }
                    EntryKind::Link => Kind::Link,
                    EntryKind::Commit => Kind::Module,
                };
                entries.push(Entry { name, kind, id: inside });
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(Self { entries })
    }

    /// Its files.
    pub fn files(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|entry| matches!(entry.kind, Kind::File { .. }))
    }
}

/// An error in reading an object that a stranger made.
fn broken<E: std::error::Error + Send + Sync + 'static>(id: ObjectId) -> impl FnOnce(E) -> exn::Exn<Error> {
    move |error| exn::Exn::new(error).raise(Error::Refused(Refusal::Broken { id }))
}
