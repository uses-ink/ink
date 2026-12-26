mod boot;
mod head;
mod list;
mod published;
mod settle;
mod sight;
mod stretch;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::{FileExt as _, MetadataExt as _};

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;
use model::{Artifact, Artifacts, Hash, Record, Route};

use crate::Squeeze;
use crate::error::Error;
use crate::whole;
pub use boot::Boot;
use head::Head;
use list::List;
pub use list::{Item, Span};
pub use published::Published;
pub use sight::Sight;
pub use stretch::Stretch;

/// A site in one file, to be served from there. It starts with a [`Head`], which says where in it the list of the site's
/// files is. Another build adds what is new at the end, and its list, and then changes the head: a reader sees one site or
/// the next, and who still reads the one before finds all of it.
///
/// A site is live before it is safe on the disk. The list says which it is, and one that is not is worth nothing once the
/// system was started anew.
#[derive(Debug)]
pub struct Pack {
    folder: Utf8PathBuf,
    /// The folder, held for its lock: one at a time writes to it.
    _own: File,
    squeeze: Squeeze,
    /// What makes the sites it takes, beside their folder.
    by: Option<Hash>,
    file: File,
    /// Whether the file is in its place, and not beside it, where no reader looks.
    placed: bool,
    /// Whether it is safe on the disk that it is there.
    named: bool,
    /// The site there.
    list: List,
    /// The files of that site, when they are kept to compare the next with.
    last: Option<Artifacts>,
}

impl Pack {
    const NAME: &str = "pack";
    /// Its name until there is a site in it.
    const NEXT: &str = "pack.next";
    /// How much is written at once.
    const PIECE: usize = 64 << 10;

    /// The pack in `folder`, which is made when it is not there, for sites compressed as `squeeze` says. It waits for
    /// whoever writes there now. `boot` is when this system was started.
    ///
    /// # Errors
    /// When the folder cannot be read or written.
    pub fn open(folder: impl Into<Utf8PathBuf>, squeeze: Squeeze, boot: Option<Boot>) -> exn::Result<Self, Error> {
        let folder = folder.into();
        let failed = || Error::Write { path: folder.clone() };
        std::fs::create_dir_all(&folder).or_raise(failed)?;
        let own = File::open(&folder).or_raise(failed)?;
        own.lock().or_raise(failed)?;
        let made = squeeze.digest();
        let there = match File::options().read(true).write(true).open(folder.join(Self::NAME)) {
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            opened => {
                let file = opened.or_raise(failed)?;
                let (_, list) = Head::list(&file).or_raise(|| Error::Read { path: folder.join(Self::NAME) })?;
                list.filter(|list| list.holds(boot.as_ref()) && list.squeeze == made).map(|list| (file, list))
            }
        };
        let placed = there.is_some();
        // Else beside what is there: it may be served still.
        let (file, list) = match there {
            // What is written to it from now on is of this start, whichever the site is of.
            Some((file, list)) => (file, List { boot, ..list }),
            None => (
                Self::beside(&folder)?,
                List { squeeze: made, by: None, boot, safe: false, files: BTreeMap::new(), record: None },
            ),
        };
        let named = placed && list.safe;
        Ok(Self { folder, _own: own, squeeze, by: None, file, placed, named, list, last: None })
    }

    /// The same, which holds on to the files it takes, to tell faster what is new in the next.
    #[must_use]
    pub fn lasting(self) -> Self {
        Self { last: Some(Artifacts::within(0)), ..self }
    }

    /// What was said of the site there when it was [settled](Self::settle); `None` when nothing that this ink can read.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn record(&self) -> exn::Result<Option<Record>, Error> {
        let text = self.list.record.map(|span| self.read(span)).transpose()?;
        Ok(text.and_then(|text| serde_json::from_slice(&text).ok()))
    }

    /// Puts a whole site live, what is new in it uncompressed. One it cannot put there whole leaves the site as it was.
    ///
    /// # Errors
    /// When it cannot be written, or has more files than a server reads the list of.
    pub fn take(&mut self, artifacts: Artifacts) -> exn::Result<(), Error> {
        self.stands()?;
        let path = self.path();
        let failed = || Error::Write { path: path.clone() };
        let mut out = Self::end(&self.file).or_raise(failed)?;
        let mut files = BTreeMap::new();
        for (route, artifact) in artifacts.iter() {
            let item = match self.same(route, artifact) {
                Ok(item) => item,
                Err(hash) => {
                    let whole = Self::add(&mut out, &artifact.bytes).or_raise(failed)?;
                    {
                        let Artifact { media, keep, page, .. } = *artifact;
                        Item { media, keep, page, hash, whole, copies: BTreeMap::new() }
                    }
                }
            };
            files.insert(route.clone(), item);
        }
        if !self.placed || files != self.list.files {
            let List { squeeze, boot, record, .. } = &self.list;
            // Where no one can tell later whether the system ran on, it is safe on the disk before it is live.
            let safe = boot.is_none();
            let next = List { squeeze: *squeeze, by: self.by, boot: boot.clone(), safe, files, record: *record };
            let head = next.put(&mut out)?;
            out.flush().or_raise(failed)?;
            drop(out);
            self.head(head, safe)?;
            self.list = next;
        }
        if self.last.is_some() {
            self.last = Some(artifacts);
        }
        Ok(())
    }

    /// Makes a list the one of this pack, and puts the pack in its place if it is not there. With `safe`, all of it is on
    /// the disk before, and that it is the one after.
    fn head(&mut self, head: Head, safe: bool) -> exn::Result<(), Error> {
        let path = self.path();
        let failed = || Error::Write { path: path.clone() };
        if safe {
            self.file.sync_data().or_raise(failed)?;
        }
        head.put(&self.file).or_raise(failed)?;
        if safe {
            self.file.sync_data().or_raise(failed)?;
        }
        let place = self.folder.join(Self::NAME);
        if !self.placed {
            std::fs::rename(&path, &place).or_raise(failed)?;
            (self.placed, self.named) = (true, false);
        }
        if safe && !self.named {
            whole::settle(&place).or_raise(failed)?;
            self.named = true;
        }
        Ok(())
    }

    /// An empty pack beside the place of the one in `folder`, instead of any that was left there.
    fn beside(folder: &Utf8Path) -> exn::Result<File, Error> {
        let path = folder.join(Self::NEXT);
        let failed = || Error::Write { path: path.clone() };
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error).or_raise(failed),
            _ => {}
        }
        let file = File::options().read(true).write(true).create_new(true).open(&path).or_raise(failed)?;
        Head::default().put(&file).or_raise(failed)?;
        Ok(file)
    }

    /// Where what is new goes. What a write that failed left there is nobody's.
    fn end(mut file: &File) -> std::io::Result<BufWriter<&File>> {
        file.seek(SeekFrom::End(0))?;
        Ok(BufWriter::with_capacity(Self::PIECE, file))
    }

    fn add(out: &mut BufWriter<&File>, bytes: &[u8]) -> std::io::Result<Span> {
        let span = Span { at: out.stream_position()?, len: u64::try_from(bytes.len()).unwrap_or(u64::MAX) };
        out.write_all(bytes)?;
        Ok(span)
    }

    /// What the list says of a file when it is the same as in the site there, or its hash.
    fn same(&self, route: &Route, artifact: &Artifact) -> Result<Item, Hash> {
        let there = self.list.files.get(route).filter(|item| item.media == artifact.media);
        let known = |item: &Item| Item { keep: artifact.keep, page: artifact.page, ..item.clone() };
        let last = self.last.as_ref().and_then(|last| last.get(route)).filter(|last| last.bytes == artifact.bytes);
        if let Some(item) = there.filter(|_| last.is_some()) {
            return Ok(known(item));
        }
        let hash = Hash::of(&artifact.bytes);
        there.filter(|item| item.hash == hash).map(known).ok_or(hash)
    }

    fn read(&self, span: Span) -> exn::Result<Vec<u8>, Error> {
        let failed = || Error::Read { path: self.path() };
        let mut bytes = vec![0; usize::try_from(span.len).or_raise(failed)?];
        self.file.read_exact_at(&mut bytes, span.at).or_raise(failed)?;
        Ok(bytes)
    }

    /// Makes sure that the file at its path is this one still: what is written to one that was deleted, nobody sees.
    fn stands(&self) -> exn::Result<(), Error> {
        let path = self.path();
        let read = || Error::Read { path: path.clone() };
        let (own, there) = (self.file.metadata().or_raise(read)?, std::fs::metadata(&path).or_raise(read)?);
        if (own.dev(), own.ino()) != (there.dev(), there.ino()) {
            exn::bail!(Error::Garbled { path });
        }
        Ok(())
    }

    fn path(&self) -> Utf8PathBuf {
        self.folder.join(if self.placed { Self::NAME } else { Self::NEXT })
    }
}
