use std::fs::File;
use std::io::{ErrorKind, Read as _, Write};
use std::sync::Arc;
use std::time::SystemTime;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;

use super::Store;
use crate::error::Error;
use crate::key::Key;

/// A store in a folder: `v1/obj/ab/cd/<rest of the key>`, each object its bytes then their BLAKE3, written to
/// `v1/tmp/` and renamed into place. A write holds `v1/lock` shared and a sweep holds it alone, so a sweep
/// never takes what another build is writing. The lock says how many bytes the store holds at most, in numbers to be
/// added up: each write adds one before it adds an object, so a sweep need not look at every object to find room.
#[derive(Debug)]
pub struct Disk {
    root: Utf8PathBuf,
}

/// What a sweep removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Swept {
    /// How many objects.
    pub objects: usize,
    /// Their bytes.
    pub bytes: u64,
}

/// An object as a sweep sees it; the order is the one they are removed in.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Object {
    used: SystemTime,
    path: Utf8PathBuf,
    size: u64,
}

impl Disk {
    /// The length of the hash at the end of an object.
    const CHECK: usize = 32;

    /// The store under `root`; the folder is made on the first write.
    #[must_use]
    pub fn new(root: impl Into<Utf8PathBuf>) -> Self {
        Self { root: root.into().join("v1") }
    }

    /// Where the object of `key` is.
    pub(super) fn path(&self, key: &Key) -> Utf8PathBuf {
        let hex = key.hex();
        let (a, rest) = hex.split_at(2);
        let (b, rest) = rest.split_at(2);
        self.root.join("obj").join(a).join(b).join(rest)
    }

    /// Removes the least recently used objects until the store holds at most `cap` bytes, and every
    /// unfinished write. While another build writes, it removes nothing.
    ///
    /// # Errors
    /// When the folder cannot be read, or an object cannot be removed.
    pub fn sweep(&self, cap: u64) -> exn::Result<Swept, Error> {
        if !self.root.is_dir() {
            return Ok(Swept::default());
        }
        let lock = self.lock()?;
        match lock.try_lock() {
            Err(std::fs::TryLockError::WouldBlock) => return Ok(Swept::default()),
            Err(std::fs::TryLockError::Error(error)) => {
                return Err(error).or_raise(|| Error::Write { path: self.root.join("lock") });
            }
            Ok(()) => {}
        }
        let mut swept = Swept::default();
        let most = Self::most(&lock).or_raise(|| Error::Read { path: self.root.join("lock") })?;
        let mut total = most.unwrap_or(u64::MAX);
        let mut objects = if total > cap { self.objects()? } else { Vec::new() };
        if total > cap {
            total = objects.iter().map(|object| object.size).sum();
        }
        objects.sort();
        for Object { path, size, .. } in objects {
            if total <= cap {
                break;
            }
            Self::gone(std::fs::remove_file(&path)).or_raise(|| Error::Write { path })?;
            total = total.saturating_sub(size);
            swept = Swept { objects: swept.objects + 1, bytes: swept.bytes + size };
        }
        lock.set_len(0)
            .and_then(|()| Self::add(&lock, total))
            .or_raise(|| Error::Write { path: self.root.join("lock") })?;
        let tmp = self.root.join("tmp");
        Self::gone(std::fs::remove_dir_all(&tmp)).or_raise(|| Error::Write { path: tmp })?;
        Ok(swept)
    }

    /// The most bytes there can be, as the writes said; `None` when they said nothing that can be added up.
    fn most(mut lock: &File) -> std::io::Result<Option<u64>> {
        let mut said = Vec::new();
        lock.read_to_end(&mut said)?;
        let (sizes, rest) = said.as_chunks();
        let known = !sizes.is_empty() && rest.is_empty();
        Ok(known.then(|| sizes.iter().fold(0, |sum: u64, size| sum.saturating_add(u64::from_le_bytes(*size)))))
    }

    /// Says that there are so many bytes more.
    fn add(mut lock: &File, size: u64) -> std::io::Result<()> {
        lock.write_all(&size.to_le_bytes())
    }

    /// Every object the store holds.
    fn objects(&self) -> exn::Result<Vec<Object>, Error> {
        let mut objects = Vec::new();
        let mut pending = vec![self.root.join("obj")];
        while let Some(dir) = pending.pop() {
            let read = || Error::Read { path: dir.clone() };
            let entries = match dir.read_dir_utf8() {
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                other => other.or_raise(read)?,
            };
            for entry in entries {
                let entry = entry.or_raise(read)?;
                let path = entry.path().to_owned();
                match entry.metadata() {
                    // The folder is the user's to empty at any time.
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    other => {
                        let meta = other.or_raise(read)?;
                        if meta.is_dir() {
                            pending.push(path);
                        } else {
                            objects.push(Object { used: meta.modified().or_raise(read)?, path, size: meta.len() });
                        }
                    }
                }
            }
        }
        Ok(objects)
    }

    /// The file whose lock says who may write.
    fn lock(&self) -> exn::Result<File, Error> {
        let path = self.root.join("lock");
        // Windows locks no file that is opened only to append.
        File::options().create(true).read(true).append(true).open(&path).or_raise(|| Error::Write { path })
    }

    /// The outcome of a removal, done too when there was nothing to remove.
    fn gone(removed: std::io::Result<()>) -> std::io::Result<()> {
        removed.or_else(|error| if error.kind() == ErrorKind::NotFound { Ok(()) } else { Err(error) })
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the store is a host: it stamps what it reads so a sweep drops the least recently used"
    )]
    fn touch(file: &File) -> std::io::Result<()> {
        file.set_modified(SystemTime::now())
    }
}

impl Store for Disk {
    fn get(&self, key: &Key) -> exn::Result<Option<Arc<[u8]>>, Error> {
        let path = self.path(key);
        let read = || Error::Read { path: path.clone() };
        let mut file = match File::open(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            other => other.or_raise(read)?,
        };
        let mut object = Vec::new();
        file.read_to_end(&mut object).or_raise(read)?;
        let sound = object
            .split_last_chunk::<{ Self::CHECK }>()
            .is_some_and(|(bytes, check)| blake3::hash(bytes).as_bytes() == check);
        if !sound {
            // It stays: whoever asked makes it again and puts that in its place.
            exn::bail!(Error::Damaged { path });
        }
        Self::touch(&file).or_raise(read)?;
        object.truncate(object.len() - Self::CHECK);
        Ok(Some(object.into()))
    }

    fn put(&self, key: &Key, bytes: &[u8]) -> exn::Result<(), Error> {
        let path = self.path(key);
        let tmp = self.root.join("tmp");
        let failed = |at: &Utf8Path| Error::Write { path: at.to_owned() };
        std::fs::create_dir_all(&self.root).or_raise(|| failed(&self.root))?;
        let lock = self.lock()?;
        lock.lock_shared().or_raise(|| failed(&self.root))?;
        // One that says nothing though there are objects stays so, and the next sweep looks at them.
        if lock.metadata().or_raise(|| failed(&self.root))?.len() > 0 || !self.root.join("obj").exists() {
            Self::add(&lock, (bytes.len() + Self::CHECK) as u64).or_raise(|| failed(&self.root))?;
        }
        for folder in [Some(tmp.as_path()), path.parent()].into_iter().flatten() {
            std::fs::create_dir_all(folder).or_raise(|| failed(folder))?;
        }
        let mut file = tempfile::NamedTempFile::new_in(&tmp).or_raise(|| failed(&tmp))?;
        file.write_all(bytes).or_raise(|| failed(&path))?;
        file.write_all(blake3::hash(bytes).as_bytes()).or_raise(|| failed(&path))?;
        file.persist(&path).map_err(|e| e.error).or_raise(|| failed(&path))?;
        Ok(())
    }
}
