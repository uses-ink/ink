use std::collections::BTreeMap;

use camino::Utf8Path;
use cap_std::fs::{Metadata, MetadataExt as _};
use rustix::time::{ClockId, clock_gettime};
use site::Blob;

/// The files of a folder as they were last read, by path.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    last: BTreeMap<String, (Stamp, Blob)>,
    now: BTreeMap<String, (Stamp, Blob)>,
}

/// What a file system says of a file that is another once the file holds something else. A program sets the date of a
/// file as it likes, and never when it was changed last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Its device and number there.
    file: (u64, u64),
    size: u64,
    /// When it was changed, in seconds and nanoseconds.
    changed: (i64, i64),
}

impl Stamp {
    /// The stamp of the file this is about.
    pub fn of(found: &Metadata) -> Self {
        Self { file: (found.dev(), found.ino()), size: found.len(), changed: (found.ctime(), found.ctime_nsec()) }
    }

    /// Whether a change made from now on gives it another. The clock that stamps files goes in steps, so one made in the
    /// step of the last would not.
    pub fn settled(self) -> bool {
        let now = clock_gettime(ClockId::RealtimeCoarse);
        self.changed < (now.tv_sec, now.tv_nsec)
    }
}

impl Seen {
    /// What the file at `path` holds, when this is its stamp still.
    pub fn take(&mut self, path: &Utf8Path, stamp: Stamp) -> Option<Blob> {
        self.last.remove(path.as_str()).filter(|(known, _)| *known == stamp).map(|(_, blob)| blob)
    }

    /// Keeps what the file at `path` held.
    pub fn keep(&mut self, path: &Utf8Path, stamp: Stamp, blob: &Blob) {
        self.now.insert(path.to_string(), (stamp, blob.clone()));
    }

    /// The folder was read, or will be read anew: what was not there is forgotten.
    pub fn turn(&mut self) {
        self.last = std::mem::take(&mut self.now);
    }
}
