//! A draft beside what is in its place: the same bytes, or a name that went elsewhere.

use exn::ResultExt;
use model::{Path, Place};

use super::Draft;
use super::contents::alike;
use crate::error::Error;

impl Draft {
    /// It under the name it has once `from`, or a folder it is in, is called `to`; whether it is one of those.
    pub fn follow(&mut self, from: &Path, to: &Path) -> bool {
        let path = if self.path == *from {
            Some(to.clone())
        } else {
            let inside = self.path.as_str().strip_prefix(from.as_str()).and_then(|rest| rest.strip_prefix('/'));
            inside.and_then(|inside| inside.parse().ok()).map(|inside| Place::At(to.clone()).under(&inside))
        };
        let follows = path.is_some();
        if let Some(path) = path {
            self.path = path;
        }
        follows
    }

    /// Whether what is in its place holds the same bytes.
    pub(super) fn same(&self) -> exn::Result<bool, Error> {
        let there = self.inbox.read(&self.path)?;
        alike(&self.file, &there, self.bytes).or_raise(|| self.failed())
    }
}
