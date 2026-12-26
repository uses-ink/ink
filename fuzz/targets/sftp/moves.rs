//! The calls that reach what is being written as well as what is in the folder: a cut and a move.

use super::{Model, Open};

impl Model {
    pub(super) fn cut(&mut self, name: Option<String>, length: usize, done: bool) {
        let Some(name) = name else { return assert!(!done, "cut what has no name") };
        if self.writes(&name) {
            for open in self.drafts(&name) {
                if let Open::Write { bytes, unsure, .. } = open {
                    if done {
                        bytes.resize(length, 0);
                    } else {
                        *unsure = true;
                    }
                }
            }
        } else if done {
            let file = self.folder.0.get_mut(&name).and_then(Option::as_mut);
            assert!(file.is_some(), "cut {name}, which is no file");
            file.unwrap().resize(length, 0);
        }
    }

    pub(super) fn rename(&mut self, from: &str, to: &str, over: bool) {
        // One that a refused call may have given up holds its name no more.
        let held = self.drafts(to).any(|open| matches!(open, Open::Write { unsure: false, .. }));
        assert!(over || !held, "took the name of a file on its way");
        let new = self.writes(from) && !self.folder.0.contains_key(from);
        assert!(self.folder.placed(to), "moved {from} to where there is no folder");
        if !new {
            let moved = self.folder.0.get(from).cloned();
            assert!(moved.is_some(), "moved {from}, which is not there");
            let moved = moved.unwrap();
            if from != to {
                let there = self.folder.0.get(to);
                assert!(there.is_none_or(|there| over && there.is_some() && moved.is_some()), "moved over {to}");
                let inside: Vec<String> = self.folder.inside(from).cloned().collect();
                for path in inside.into_iter().chain([from.to_owned()]) {
                    let entry = self.folder.0.remove(&path).unwrap();
                    self.folder.0.insert(format!("{to}{}", &path[from.len()..]), entry);
                }
            }
        }
        if from != to {
            self.forget(to);
            let under = format!("{from}/");
            for open in self.open.values_mut() {
                if let Open::Write { path, gone: false, .. } = open
                    && (*path == from || path.starts_with(&under))
                {
                    *path = format!("{to}{}", &path[from.len()..]);
                }
            }
        }
    }
}
