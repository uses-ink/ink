//! Every state a folder was in and can go back to. A file has a number, which it keeps as long as it is not sent
//! anew, as the one on a disk does: states differ by these, and they take room once.

use std::collections::{BTreeMap, BTreeSet};

use disk::Room;
use model::Change;

use super::plain::Plain;

type Tree = BTreeMap<String, Option<(u64, Vec<u8>)>>;

pub struct States {
    now: Tree,
    /// Those before, the last one first.
    before: Vec<Tree>,
    /// Whether the folder changed since a build read it: then what was before that is kept already.
    changed: bool,
    /// Whether one came since they were trimmed.
    grown: bool,
    room: Room,
    next: u64,
}

fn within(path: &str, folder: &str) -> bool {
    path == folder || path.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

fn plain(tree: &Tree) -> Plain {
    let bytes = |file: &Option<(u64, Vec<u8>)>| file.as_ref().map(|(_, bytes)| bytes.clone());
    Plain(tree.iter().map(|(path, file)| (path.clone(), bytes(file))).collect())
}

impl States {
    pub fn new(seeded: &Plain, room: Room) -> Self {
        let mut states = Self { now: Tree::new(), before: Vec::new(), changed: false, grown: true, room, next: 0 };
        for (path, bytes) in &seeded.0 {
            let file = bytes.as_ref().map(|bytes| states.file(bytes));
            states.now.insert(path.clone(), file);
        }
        states
    }

    fn file(&mut self, bytes: &[u8]) -> (u64, Vec<u8>) {
        self.next += 1;
        (self.next, bytes.to_vec())
    }

    pub fn now(&self) -> Plain {
        plain(&self.now)
    }

    /// Something is about to change.
    fn change(&mut self) {
        if !self.changed {
            self.grown |= !self.before.is_empty();
            self.before.insert(0, self.now.clone());
            self.changed = true;
        }
    }

    pub fn put(&mut self, path: &str, bytes: &[u8]) {
        // As it is there, it is no change.
        if self.now.get(path).is_some_and(|file| file.as_ref().is_some_and(|(_, held)| held == bytes)) {
            return;
        }
        self.change();
        for (at, _) in path.match_indices('/') {
            self.now.entry(path[..at].to_owned()).or_insert(None);
        }
        let file = self.file(bytes);
        self.now.insert(path.to_owned(), Some(file));
    }

    pub fn remove(&mut self, path: &str) {
        self.change();
        self.now.retain(|other, _| !within(other, path));
    }

    pub fn rename(&mut self, from: &str, to: &str) {
        self.change();
        let moved: Vec<String> = self.now.keys().filter(|path| within(path, from)).cloned().collect();
        let held: Vec<_> = moved.iter().map(|path| (path.clone(), self.now.remove(path).unwrap())).collect();
        for (path, file) in held {
            self.now.insert(format!("{to}{}", &path[from.len()..]), file);
        }
    }

    /// What is past the number of changes, or takes too much room that nothing later holds, goes.
    pub fn build(&mut self) {
        self.changed = false;
        if !std::mem::take(&mut self.grown) || self.before.is_empty() {
            return;
        }
        let ids =
            |tree: &Tree| tree.values().flatten().map(|(id, bytes)| (*id, bytes.len() as u64)).collect::<Vec<_>>();
        let mut seen: BTreeSet<u64> =
            ids(&self.now).into_iter().chain(ids(&self.before[0])).map(|(id, _)| id).collect();
        let (mut left, mut kept) = (self.room.total_bytes, 1);
        while let Some(tree) = self.before.get(kept) {
            let own: u64 = ids(tree).into_iter().filter(|(id, _)| seen.insert(*id)).map(|(_, bytes)| bytes).sum();
            if kept >= self.room.changes.get() || own > left {
                break;
            }
            left -= own;
            kept += 1;
        }
        self.before.truncate(kept);
    }

    /// `Err` is not told apart: there is one way an undo that can be done fails here.
    pub fn undo(&mut self, steps: usize) -> Option<bool> {
        let Some(back) = self.before.get(steps - 1).cloned() else { return Some(false) };
        if plain(&back) == self.now() {
            return None;
        }
        self.changed = true;
        if steps > 1 {
            self.grown = true;
            self.before.insert(0, back);
        }
        std::mem::swap(&mut self.now, &mut self.before[0]);
        self.tidy();
        Some(true)
    }

    fn tidy(&mut self) {
        let now = &self.now;
        self.before.retain(|tree| tree != now);
    }

    pub fn restart(&mut self) {
        (self.changed, self.grown) = (false, true);
        self.tidy();
    }

    /// What each step did, to files.
    pub fn history(&self) -> Vec<Vec<(Change, String)>> {
        let mut after = &self.now;
        let mut all = Vec::new();
        for before in &self.before {
            let file = |tree: &Tree, path: &str| tree.get(path).and_then(|file| file.as_ref().map(|(id, _)| *id));
            let paths: BTreeSet<&String> = after.keys().chain(before.keys()).collect();
            let change = |path: &String| {
                let change = match (file(before, path), file(after, path)) {
                    (None, Some(_)) => Change::New,
                    (Some(_), None) => Change::Removed,
                    (Some(one), Some(other)) if one != other => Change::Changed,
                    _ => return None,
                };
                Some((change, path.clone()))
            };
            all.push(paths.into_iter().filter_map(change).collect());
            after = before;
        }
        all
    }
}
