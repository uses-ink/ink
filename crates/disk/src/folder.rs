mod got;
mod listed;
mod seen;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::sync::atomic::AtomicU64;

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, FileType};
use exn::ResultExt;
use model::{Ending, Path, Problem};
use rayon::prelude::*;
use site::{Scan, Tree};

use crate::dir::Dir as Disk;
use crate::error::Error;
use crate::listed::Listed as _;
use got::Got;
use seen::{Seen, Stamp};

/// A folder on disk, read the way an upload is: hidden folders and earlier builds skipped, links refused,
/// limits applied. Everything is opened from the folder itself, so nothing outside it is read, even when a
/// file is swapped for a link while ink reads.
#[derive(Debug, Clone)]
pub struct Folder {
    root: Utf8PathBuf,
    /// What it held when it was last read; `None` when that is not kept.
    seen: Option<Seen>,
}

/// Something found in a folder: its name from the root, when it has one, and what it is.
struct Entry {
    name: Result<Utf8PathBuf, OsString>,
    kind: FileType,
    /// Of a file, when what files hold is kept.
    stamp: Option<Stamp>,
}

impl Entry {
    fn text(&self) -> Result<&str, &OsString> {
        self.name.as_ref().map(|path| path.as_str())
    }
}

impl Folder {
    /// How many files are read before they are looked at.
    const ONCE: usize = 512;

    /// The folder at `root`.
    #[must_use]
    pub fn new(root: impl Into<Utf8PathBuf>) -> Self {
        Self { root: root.into(), seen: None }
    }

    /// The same folder, which holds on to what it reads and reads a file again only once it was changed.
    #[must_use]
    pub fn lasting(self) -> Self {
        Self { seen: Some(Seen::default()), ..self }
    }

    /// Where it is.
    #[must_use]
    pub fn root(&self) -> &Utf8Path {
        &self.root
    }

    /// Whether `path` is this folder or in it, links followed, whether or not it is there yet.
    #[must_use]
    pub fn holds(&self, path: &Utf8Path) -> bool {
        Disk::resolved(path).starts_with(Disk::resolved(&self.root))
    }

    /// Reads every file into `scan`.
    ///
    /// # Errors
    /// When the folder or a file cannot be read, or the folder passes the scan's limits.
    pub fn read(&mut self, mut scan: Scan) -> exn::Result<Tree, Error> {
        let mut seen = self.seen.take();
        let tree = self.scan(&mut scan, seen.as_mut());
        if let Some(seen) = &mut seen {
            seen.turn();
        }
        self.seen = seen;
        tree.map(|()| scan.finish())
    }

    /// Reads only these files into `scan`, but for those that are gone.
    ///
    /// # Errors
    /// As [`read`](Self::read).
    pub fn some<'a>(&self, paths: impl IntoIterator<Item = &'a Path>, mut scan: Scan) -> exn::Result<Tree, Error> {
        let root = || Error::Read { path: self.root.clone() };
        let dir = Dir::open_ambient_dir(&self.root, ambient_authority()).or_raise(root)?;
        let files = paths.into_iter().filter(|path| dir.is_file(path.as_str()));
        self.files(&dir, files.map(|path| (path.as_str().into(), None)).collect(), &mut scan, None)?;
        Ok(scan.finish())
    }

    fn scan(&self, scan: &mut Scan, mut seen: Option<&mut Seen>) -> exn::Result<(), Error> {
        let root = || Error::Read { path: self.root.clone() };
        let taken =
            |result: exn::Result<(), site::Error>| result.or_raise(|| Error::Refused { path: self.root.clone() });
        self.check()?;
        let dir = Dir::open_ambient_dir(&self.root, ambient_authority()).or_raise(root)?;
        let mut left = self.list(&dir, Utf8Path::new(""), scan.room(), seen.is_some())?;
        loop {
            let files = std::iter::from_fn(|| {
                let next = left.pop_if(|entry| entry.kind.is_file() && entry.name.is_ok())?;
                Some((next.name.ok()?, next.stamp))
            });
            let files: Vec<_> = files.take(Self::ONCE).collect();
            if !files.is_empty() {
                self.files(&dir, files, scan, seen.as_deref_mut())?;
                continue;
            }
            let Some(Entry { name, kind, .. }) = left.pop() else { break };
            let path = match name {
                Ok(path) => path,
                Err(name) => {
                    taken(scan.refuse(&name.to_string_lossy(), Problem::FileName))?;
                    continue;
                }
            };
            let read = || Error::Read { path: self.root.join(&path) };
            if kind.is_symlink() {
                taken(scan.refuse(path.as_str(), Problem::FileLink))?;
            } else if kind.is_dir() {
                let hidden = path.file_name().is_some_and(|name| name.starts_with('.'));
                if hidden || dir.is_file(path.join(crate::dir::mark::Mark::NAME)) {
                    taken(scan.hidden(&format!("{path}/")))?;
                    continue;
                }
                taken(scan.folder())?;
                let inside = dir.open_dir(&path).or_raise(read)?;
                left.extend(self.list(&inside, &path, scan.room(), seen.is_some())?);
            } else {
                taken(scan.refuse(path.as_str(), Problem::FileKind(Ending::default())))?;
            }
        }
        Ok(())
    }

    /// Whether there is a folder at all, for a host that does something else with it first.
    ///
    /// # Errors
    /// When there is none, or a file in its place.
    pub fn check(&self) -> exn::Result<(), Error> {
        let path = || self.root.clone();
        match std::fs::metadata(&self.root) {
            Ok(found) if found.is_dir() => Ok(()),
            Ok(_) => exn::bail!(Error::File { path: path() }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => exn::bail!(Error::Missing { path: path() }),
            Err(error) => Err(exn::Exn::new(error).raise(Error::Read { path: path() })),
        }
    }

    /// Reads files of the folder, all at once, and takes them into `scan` in their order: one that was `seen` as it is
    /// now is not read.
    fn files(
        &self,
        dir: &Dir,
        files: Vec<(Utf8PathBuf, Option<Stamp>)>,
        scan: &mut Scan,
        mut seen: Option<&mut Seen>,
    ) -> exn::Result<(), Error> {
        let known = files.into_iter().map(|(path, stamp)| {
            let blob = seen.as_deref_mut().zip(stamp).and_then(|(seen, stamp)| seen.take(&path, stamp));
            (path, stamp.zip(blob))
        });
        let known: Vec<_> = known.collect();
        let (left, most) = (AtomicU64::new(scan.left()), scan.most());
        let read = known.into_par_iter().map(|(path, known)| {
            let got =
                known.map_or_else(|| Got::read(dir, &path, most, &left), |known| Ok(Got::Blob(Some(known.0), known.1)));
            (path, got)
        });
        for (path, got) in read.collect::<Vec<_>>() {
            let refused = || Error::Refused { path: self.root.clone() };
            let unread = || Error::Read { path: self.root.join(&path) };
            let (name, mut got) = (path.as_str(), got.or_raise(unread)?);
            if matches!(got, Got::Full) {
                // Some of those that took its room may have been refused since.
                got = Got::read(dir, &path, most, &AtomicU64::new(scan.left())).or_raise(unread)?;
            }
            match got {
                Got::Link => scan.refuse(name, Problem::FileLink),
                Got::Other => scan.refuse(name, Problem::FileKind(Ending::default())),
                Got::Big(size) => scan.big(name, size),
                Got::Full => Err(scan.full()),
                Got::Blob(stamp, blob) => {
                    if let Some((seen, stamp)) = seen.as_deref_mut().zip(stamp) {
                        seen.keep(&path, stamp, &blob);
                    }
                    scan.blob(name, blob)
                }
            }
            .or_raise(refused)?;
        }
        Ok(())
    }

    /// What `dir`, at `path` from the root, holds, last name first. It stops one past `room`, enough for the
    /// scan to see the folder holds too much. Files have their stamps when `stamped`.
    fn list(&self, dir: &Dir, path: &Utf8Path, room: usize, stamped: bool) -> exn::Result<Vec<Entry>, Error> {
        let read = || Error::Read { path: self.root.join(path) };
        let mut entries = Vec::new();
        for entry in dir.entries().or_raise(read)?.take(room.saturating_add(1)) {
            let entry = entry.or_raise(read)?;
            // With `/` on every system, as a path of a site is written.
            let name = entry.file_name().into_string().map(|name| match path.as_str() {
                "" => name.into(),
                folder => format!("{folder}/{name}").into(),
            });
            let kind = entry.what().or_raise(read)?;
            // One that is gone or changed its kind since is looked at when it is read.
            let found = if stamped && kind.is_file() { entry.metadata().ok() } else { None };
            let stamp = found.as_ref().and_then(Stamp::of);
            entries.push(Entry { name, kind, stamp });
        }
        // As text: they are in one folder, so a path need not be taken apart to be compared.
        entries.sort_by(|a, b| b.text().cmp(&a.text()));
        Ok(entries)
    }
}
