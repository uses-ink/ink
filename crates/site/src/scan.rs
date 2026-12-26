mod blob;

use std::collections::BTreeMap;

pub use blob::Blob;
use model::{Fate, Over, Path, Problem, Report, Size};

use crate::error::Error;
use crate::host::Limits;

/// Collects a folder's files as a host finds them, applying the limits once, at the edge.
#[derive(Debug)]
pub struct Scan {
    limits: Limits,
    /// Whether it takes what is hidden too.
    open: bool,
    blobs: BTreeMap<Path, Blob>,
    bytes: u64,
    /// Folders walked into; they are in no report, and still work to walk.
    folders: usize,
    report: Report,
}

/// A folder, scanned: the files ink may read, and the report of those it will not.
#[derive(Debug, Clone)]
pub struct Tree {
    blobs: BTreeMap<Path, Blob>,
    report: Report,
}

impl Scan {
    /// An empty scan under these limits.
    #[must_use]
    pub fn new(limits: Limits) -> Self {
        let report = Report::within(limits.notes);
        Self { limits, open: false, blobs: BTreeMap::new(), bytes: 0, folders: 0, report }
    }

    /// The same, for a host that asks for hidden files by name: it takes them like others.
    #[must_use]
    pub fn open(self) -> Self {
        Self { open: true, ..self }
    }

    /// Takes a file. A file past a per-file limit or with a bad name is reported and left out.
    ///
    /// # Errors
    /// When the folder passes the host's count or size limit: the build stops.
    pub fn file(&mut self, name: &str, bytes: Vec<u8>) -> exn::Result<(), Error> {
        self.blob(name, bytes.into())
    }

    /// Takes a file whose hash is known, as [`file`](Self::file) does.
    ///
    /// # Errors
    /// As [`file`](Self::file).
    pub fn blob(&mut self, name: &str, blob: Blob) -> exn::Result<(), Error> {
        let Ok(path) = name.parse::<Path>() else {
            return self.refuse(name, Problem::FileName);
        };
        if path.is_hidden() && !self.open {
            return self.hidden(name);
        }
        if path.depth() > self.limits.folders {
            return self.refuse(name, Problem::FileDeep(self.limits.folders));
        }
        let size = u64::try_from(blob.bytes.len()).unwrap_or(u64::MAX);
        if !self.admits(size) {
            return self.big(name, size);
        }
        if self.blobs.contains_key(&path) {
            return self.refuse(name, Problem::FileTwice(path));
        }
        self.count()?;
        self.bytes = self.bytes.saturating_add(size);
        if self.bytes > self.limits.total_bytes {
            return Err(self.full());
        }
        self.blobs.insert(path, blob);
        Ok(())
    }

    /// Whether a file of `size` bytes fits the per-file limit. A host asks before reading a file, so it
    /// never holds one too big, and records one that does not with [`Self::big`].
    #[must_use]
    pub fn admits(&self, size: u64) -> bool {
        size <= self.limits.file_bytes
    }

    /// The most bytes a host reads of one file: one past the limit, enough to see it does not fit.
    #[must_use]
    pub fn most(&self) -> u64 {
        self.limits.file_bytes.saturating_add(1)
    }

    /// How many more bytes its files may have together.
    #[must_use]
    pub fn left(&self) -> u64 {
        self.limits.total_bytes.saturating_sub(self.bytes)
    }

    /// Why no other file is taken once there is no byte [`left`](Self::left) for it.
    #[must_use]
    pub fn full(&self) -> exn::Exn<Error> {
        exn::Exn::new(Error::TooBig { limit: Size(self.limits.total_bytes) })
    }

    /// Records a file too big to read.
    ///
    /// # Errors
    /// When the folder passes the host's count limit.
    pub fn big(&mut self, name: &str, size: u64) -> exn::Result<(), Error> {
        self.refuse(name, Problem::FileBig(Over { size: Size(size), limit: Size(self.limits.file_bytes) }))
    }

    /// Counts a folder the host walks into, so a folder of folders has an end too.
    ///
    /// # Errors
    /// When the folder passes the host's count limit.
    pub fn folder(&mut self) -> exn::Result<(), Error> {
        self.count()?;
        self.folders += 1;
        Ok(())
    }

    /// Records a hidden folder the host did not walk into (`.git/`).
    ///
    /// # Errors
    /// When the folder passes the host's count limit.
    pub fn hidden(&mut self, name: &str) -> exn::Result<(), Error> {
        self.count()?;
        self.report.add(name, Fate::Hidden, Vec::new());
        Ok(())
    }

    /// Records a file the host would not read (a symbolic link, a name that is not UTF-8).
    ///
    /// # Errors
    /// When the folder passes the host's count limit.
    pub fn refuse(&mut self, name: &str, problem: Problem) -> exn::Result<(), Error> {
        self.count()?;
        self.report.leave(name, problem, Vec::new());
        Ok(())
    }

    /// How many more things the folder may hold.
    #[must_use]
    pub fn room(&self) -> usize {
        self.limits.files.saturating_sub(self.blobs.len() + self.folders + self.report.files().len())
    }

    /// Counts one more thing found in the folder, whatever becomes of it.
    fn count(&self) -> exn::Result<(), Error> {
        if self.room() == 0 {
            exn::bail!(Error::TooMany { limit: self.limits.files });
        }
        Ok(())
    }

    /// The scanned folder.
    #[must_use]
    pub fn finish(self) -> Tree {
        Tree { blobs: self.blobs, report: self.report }
    }
}

impl Tree {
    /// The file at a path.
    #[must_use]
    pub fn get(&self, path: &Path) -> Option<&Blob> {
        self.blobs.get(path)
    }

    /// The same with the files of another.
    #[must_use]
    pub fn with(mut self, other: Self) -> Self {
        self.blobs.extend(other.blobs);
        self
    }

    /// Every file, by path.
    pub fn iter(&self) -> impl Iterator<Item = (&Path, &Blob)> {
        self.blobs.iter()
    }

    /// What the scan already reported (hidden, refused, too big).
    #[must_use]
    pub fn report(&self) -> &Report {
        &self.report
    }
}
