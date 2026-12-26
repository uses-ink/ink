//! A folder that everything in the writer's is in: sent by its name onto nothing, what was in it was probably meant.

use model::{Path, Place};

use crate::Inbox;

impl Inbox {
    /// Whether it holds nothing at all.
    #[must_use]
    pub fn bare(&self) -> bool {
        self.list(&Place::Root).is_ok_and(|all| all.is_empty())
    }

    /// The one folder that all it holds is in, with something in it, when all came at once: one undo takes it back. None
    /// when its name keeps it off the site, as such a one is sent by that name on purpose.
    #[must_use]
    pub fn wrapping(&self) -> Option<Path> {
        let all = self.list(&Place::Root).ok()?;
        let [(name, found)] = all.as_slice() else { return None };
        let folder: Path = name.parse().ok()?;
        let filled = found.folder && !self.list(&Place::At(folder.clone())).ok()?.is_empty();
        (filled && !folder.is_private() && self.first()).then_some(folder)
    }
}
