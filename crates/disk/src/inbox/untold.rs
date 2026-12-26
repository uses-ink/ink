use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use model::{Change, Path};

use super::Inbox;

/// What came through one [`Inbox`] since whoever has it last asked for a build. Another build may take it in and tell
/// somebody else, so they say with theirs what they are to be told of.
#[derive(Debug, Default)]
pub(super) struct Untold(Mutex<BTreeMap<Path, Change>>);

impl Untold {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<Path, Change>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Inbox {
    /// A file or a folder is at `path` now, in the place of another if it is `over` one.
    pub(super) fn came(&self, path: &Path, over: bool) {
        let change = if over { Change::Changed } else { Change::New };
        // One that was new and changed since is new to who was told of neither.
        self.untold.lock().entry(path.clone()).or_insert(change);
    }

    /// Each file or folder that came through this since the last time this was asked, and whether it was there before.
    #[must_use]
    pub fn untold(&self) -> BTreeMap<Path, Change> {
        std::mem::take(&mut *self.untold.lock())
    }
}
