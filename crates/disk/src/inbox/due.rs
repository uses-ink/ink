use std::fs::File;
use std::io::{self, ErrorKind};
use std::sync::atomic::{AtomicBool, Ordering};

use camino::{Utf8Path, Utf8PathBuf};

/// Whether a folder changed since the last build that read it: a file that is there as long as one is due, so that a
/// server that was killed knows after. All of it is called with the inbox locked.
#[derive(Debug)]
pub struct Due {
    path: Utf8PathBuf,
    /// Whether it changed since a build began to read it.
    changed: AtomicBool,
}

impl Due {
    pub fn at(path: &Utf8Path) -> Self {
        Self { path: path.to_owned(), changed: AtomicBool::new(false) }
    }

    /// Whether it changed since a build began to read it.
    pub fn raised(&self) -> bool {
        self.changed.load(Ordering::Relaxed)
    }

    /// Whether one is due.
    pub fn there(&self) -> io::Result<bool> {
        self.path.try_exists()
    }

    /// Says that the folder is about to change; that is safe on the disk before it does.
    pub fn raise(&self) -> io::Result<()> {
        if !self.raised() {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder)?;
                File::create(&self.path)?;
                File::open(folder)?.sync_all()?;
            }
            self.changed.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// A build reads the folder from now on.
    pub fn read(&self) {
        self.changed.store(false, Ordering::Relaxed);
    }

    /// The build is done: none is due, unless the folder changed meanwhile.
    pub fn clear(&self) -> io::Result<()> {
        if self.raised() {
            return Ok(());
        }
        match std::fs::remove_file(&self.path) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}
