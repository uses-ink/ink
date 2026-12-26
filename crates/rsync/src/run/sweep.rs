use std::collections::BTreeSet;

use disk::Found;
use model::{Path, Place};

use super::Run;
use crate::list::{Entry, Kind};

/// Deletes what is here and not in the list. A rule can spare something, and then the folders it is in stay too.
pub struct Sweep<'a> {
    run: &'a Run<'a>,
    gone: Vec<Gone>,
}

/// Something that was deleted, or would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    pub name: Vec<u8>,
    pub folder: bool,
}

impl<'a> Sweep<'a> {
    pub fn new(run: &'a Run<'a>) -> Self {
        Self { run, gone: Vec::new() }
    }

    /// Goes over every folder all of which is in the list.
    pub fn all(mut self) -> Vec<Gone> {
        let listed = || self.run.list.iter().filter(|entry| !entry.twice);
        // A link sent as one is not kept, so what was here by its name would stay although the client has it no more.
        let links = self.run.order.fields.links;
        let known: BTreeSet<Path> = listed()
            .filter(|entry| !(links && entry.kind == Kind::Link))
            .filter_map(|entry| match self.run.place(entry) {
                Ok(Place::At(path)) => Some(path),
                _ => None,
            })
            .collect();
        let folders: Vec<_> = listed().filter(|entry| entry.whole).collect();
        for folder in folders {
            if let Ok(place) = self.run.place(folder) {
                let within: &[u8] = if folder.is_top() { b"" } else { &folder.name };
                self.within(within, &place, false, &known);
            }
        }
        self.gone
    }

    /// Makes room for a file where there is a folder.
    pub fn folder(mut self, entry: &Entry, path: &Path) -> Vec<Gone> {
        if let Ok(found) = self.run.inbox.find(&Place::At(path.clone())) {
            self.one(&entry.name, path, found, false);
        }
        self.gone
    }

    /// Deletes what is in a folder but for what is known, and says whether nothing is left.
    fn within(&mut self, name: &[u8], place: &Place, deep: bool, known: &BTreeSet<Path>) -> bool {
        // One that is not here has nothing to delete.
        let Ok(there) = self.run.inbox.list(place) else { return true };
        let mut empty = true;
        for (called, found) in there {
            let Ok(path) = place.inside(&called) else { continue };
            let name = if name.is_empty() { called.into_bytes() } else { [name, b"/", called.as_bytes()].concat() };
            empty &= !known.contains(&path) && self.one(&name, &path, found, deep);
        }
        empty
    }

    /// Deletes one thing, and says whether it is gone.
    fn one(&mut self, name: &[u8], path: &Path, found: Found, deep: bool) -> bool {
        let folder = found.folder;
        // A folder goes when nothing is left in it, whatever has come and gone there since.
        let known = self.run.before.get(path).is_some_and(|was| folder && was.folder || found == *was);
        if !known || self.run.rules.spare(name, folder, deep) {
            return false;
        }
        if folder && !self.within(name, &Place::At(path.clone()), true, &BTreeSet::new()) {
            return false;
        }
        if !self.run.order.dry {
            let inbox = self.run.inbox;
            if let Err(error) = if folder { inbox.clear(path) } else { inbox.remove(path) } {
                self.run.tally().refuse(disk::Refusal::of(&error));
                return false;
            }
            self.run.tally().changed = true;
        }
        self.gone.push(Gone { name: name.to_vec(), folder });
        true
    }
}
