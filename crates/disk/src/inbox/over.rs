use std::sync::{Arc, PoisonError};

use cap_std::fs::MetadataExt as _;
use exn::Exn;
use model::Path;

use super::{Held, Inbox};
use crate::error::Error;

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
    /// The length of the file at `path`, if a draft has its place now.
    pub(super) fn taken(inbox: &Inbox, path: &Path) -> Option<u64> {
        let there = inbox.files().metadata(path.as_str()).ok()?;
        let claimed = inbox.claimed.lock().unwrap_or_else(PoisonError::into_inner);
        claimed.contains(&(there.dev(), there.ino())).then_some(there.len())
    }

    /// Why a draft of `path` has no room to be `bytes` long, `more` than it is. It is another upload only while that is
    /// why: one has the place of the file now, the draft has none, and with that place this would be taken.
    pub(super) fn refused(
        inbox: &Inbox,
        path: &Path,
        without: bool,
        held: Held,
        (bytes, more): (u64, u64),
        full: Exn<Error>,
    ) -> Exn<Error> {
        // As whoever has the place may: nothing is asked for up to the length of that file.
        let fits = |old: u64| {
            let rest = Held { bytes: held.bytes.saturating_sub(old), ..held };
            bytes <= old || rest.admit(inbox.room(), 0, more).is_ok()
        };
        let other = without && Self::taken(inbox, path).is_some_and(fits);
        if other { full.raise(Error::Twice { path: path.as_str().into() }) } else { full }
    }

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
