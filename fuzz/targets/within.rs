//! A writer's folder in a temporary directory, and the check that nothing got out of it or past its room.

use std::path::Path;
use std::sync::Arc;

use camino::Utf8PathBuf;
use disk::{Inbox, Places, Room};

/// The most a folder of a target holds.
pub const ROOM: Room =
    Room { files: 8, file_bytes: 1000, total_bytes: 3000, changes: std::num::NonZeroUsize::MIN, spare: 0 };

/// What stands beside the folder, which nothing may change.
const BESIDE: &str = "beside";

pub struct Within {
    pub temp: tempfile::TempDir,
}

impl Within {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join(BESIDE), "mine").unwrap();
        Self { temp }
    }

    pub fn path(&self, name: &str) -> Utf8PathBuf {
        Utf8PathBuf::from_path_buf(self.temp.path().join(name)).unwrap()
    }

    pub fn inbox(&self) -> Arc<Inbox> {
        Arc::new(Inbox::open(Places::under(&self.path("")), ROOM).unwrap())
    }

    /// Checks the folder `files`, and that beside it there is only what is named.
    pub fn check(&self, files: &str, beside: &[&str]) {
        assert_eq!(std::fs::read(self.temp.path().join(BESIDE)).unwrap(), b"mine");
        for entry in std::fs::read_dir(self.temp.path()).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(name == BESIDE || beside.contains(&name.as_str()), "{name} is beside the folder");
        }
        let (count, bytes) = Self::walk(&self.temp.path().join(files));
        assert!(count <= ROOM.files as u64 && bytes <= ROOM.total_bytes, "{count} files of {bytes} bytes");
    }

    /// How many files there are, and their bytes; no link may be among them.
    fn walk(folder: &Path) -> (u64, u64) {
        let Ok(entries) = std::fs::read_dir(folder) else { return (0, 0) };
        entries.map(Result::unwrap).fold((0, 0), |(count, bytes), entry| {
            let found = entry.path().symlink_metadata().unwrap();
            assert!(!found.is_symlink(), "a link in the folder");
            let (more, size) = if found.is_dir() { Self::walk(&entry.path()) } else { (1, found.len()) };
            (count + more, bytes + size)
        })
    }
}

/// Whether a text can be shown in a terminal as it is.
pub fn plain(text: &str) {
    assert_eq!(model::Visible::of(text), text, "it would steer a terminal");
}
