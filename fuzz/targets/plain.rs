//! A writer's folder as a plain model has it: what every way of uploading is held against.

use std::collections::BTreeMap;
use std::path::Path;

use disk::{Inbox, Room};

/// What is at each path: a file's bytes, or `None` for a folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plain(pub BTreeMap<String, Option<Vec<u8>>>);

impl Plain {
    /// What a folder on the disk holds.
    pub fn read(folder: &Path) -> Self {
        let mut all = BTreeMap::new();
        let mut left = vec![(String::new(), folder.to_owned())];
        while let Some((above, folder)) = left.pop() {
            for entry in std::fs::read_dir(folder).unwrap().map(Result::unwrap) {
                let path = format!("{above}{}", entry.file_name().into_string().unwrap());
                if entry.file_type().unwrap().is_dir() {
                    left.push((format!("{path}/"), entry.path()));
                    all.insert(path, None);
                } else {
                    all.insert(path, Some(std::fs::read(entry.path()).unwrap()));
                }
            }
        }
        Self(all)
    }

    /// A folder that has something in it already, made in `files` before it is opened.
    pub fn seeded(files: &Path) -> Self {
        std::fs::create_dir_all(files.join("d")).unwrap();
        std::fs::write(files.join("old.md"), "old").unwrap();
        std::fs::write(files.join("d/x.md"), "in").unwrap();
        Self::read(files)
    }

    pub fn file(&self, path: &str) -> Option<&Vec<u8>> {
        self.0.get(path).and_then(Option::as_ref)
    }

    pub fn is_folder(&self, path: &str) -> bool {
        self.0.get(path).is_some_and(Option::is_none)
    }

    /// Whether the folder something of this path goes in is there.
    pub fn placed(&self, path: &str) -> bool {
        Self::above(path).last().is_none_or(|above| self.is_folder(above))
    }

    pub fn inside(&self, folder: &str) -> impl Iterator<Item = &String> {
        let under = format!("{folder}/");
        self.0.keys().filter(move |path| path.starts_with(&under))
    }

    /// The folders above a path, the top one first.
    fn above(path: &str) -> impl Iterator<Item = &str> {
        path.match_indices('/').map(|(at, _)| &path[..at])
    }

    /// Makes the folders above a path, and says whether they could all be: none is when one cannot.
    pub fn parents(&mut self, path: &str, room: Room, more: usize) -> bool {
        let missing: Vec<&str> = Self::above(path).filter(|above| !self.is_folder(above)).collect();
        let blocked = missing.iter().any(|above| self.0.contains_key(*above));
        if blocked || !missing.is_empty() && self.0.len() + more + missing.len() > room.files {
            return false;
        }
        for above in missing {
            self.0.insert(above.to_owned(), None);
        }
        true
    }

    /// Makes a folder and those above it.
    pub fn folders(&mut self, path: &str, room: Room) -> bool {
        self.parents(&format!("{path}/"), room, 0)
    }

    /// Whether a file of this many bytes may start on its way to this path.
    pub fn admits(&self, path: &str, length: u64, room: Room) -> bool {
        let old = self.file(path).map(|old| old.len() as u64);
        let total: u64 = self.0.values().flatten().map(|file| file.len() as u64).sum();
        // One that is no longer than what it takes the place of makes the folder no larger.
        let grows = old.is_none_or(|old| length > old);
        (old.is_some() || self.0.len() < room.files)
            && length <= room.file_bytes
            // What it takes the place of goes once it is whole.
            && (!grows || length == 0 || total - old.unwrap_or_default() + length <= room.total_bytes)
    }

    /// Puts a file there as an upload does, if a folder with this room takes it.
    pub fn put(&mut self, path: &str, bytes: &[u8], room: Room) -> bool {
        let kept = self.admits(path, bytes.len() as u64, room)
            && !self.is_folder(path)
            && self.parents(path, room, usize::from(self.file(path).is_none()));
        if kept {
            self.0.insert(path.to_owned(), Some(bytes.to_vec()));
        }
        kept
    }

    /// Takes away a file, and the folders that are empty without it.
    pub fn take(&mut self, path: &str) {
        if self.file(path).is_none() {
            return;
        }
        self.0.remove(path);
        let above: Vec<&str> = Self::above(path).collect();
        for folder in above.into_iter().rev() {
            if self.inside(folder).next().is_some() {
                break;
            }
            self.0.remove(folder);
        }
    }

    /// Checks the folder against this, and that the inbox counts what is in it.
    pub fn check(&self, folder: &Path, inbox: &Inbox) {
        let real = Self::read(folder);
        assert_eq!(&real, self, "the folder is not what was sent to it");
        real.counted(inbox);
    }

    pub fn counted(&self, inbox: &Inbox) {
        let bytes: u64 = self.0.values().flatten().map(|file| file.len() as u64).sum();
        let held = inbox.held();
        assert_eq!((held.files, held.bytes), (self.0.len(), bytes), "the inbox counts other than what it holds");
    }
}
