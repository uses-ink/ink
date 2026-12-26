use std::sync::{Arc, PoisonError};

use cap_std::fs::MetadataExt as _;
use model::Path;

use super::Inbox;

/// The place of a file that one draft takes: it needs no room for as long as it is no longer than that file. One draft
/// of a file has it at a time, or any number of them would be free.
#[derive(Debug)]
pub(super) struct Over {
    inbox: Arc<Inbox>,
    file: (u64, u64),
    /// Bytes of the file.
    pub bytes: u64,
}

impl Over {
    pub(super) fn claim(inbox: &Arc<Inbox>, path: &Path, bytes: u64) -> Option<Self> {
        let there = inbox.files().metadata(path.as_str()).ok()?;
        let file = (there.dev(), there.ino());
        let claimed = inbox.claimed.lock().unwrap_or_else(PoisonError::into_inner).insert(file);
        claimed.then(|| Self { inbox: Arc::clone(inbox), file, bytes })
    }
}

impl Drop for Over {
    fn drop(&mut self) {
        self.inbox.claimed.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.file);
    }
}
