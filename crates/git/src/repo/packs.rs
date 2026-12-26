use std::collections::BTreeSet;
use std::fs::File;
use std::io::{ErrorKind, Read as _};

use camino::Utf8PathBuf;
use disk::whole;
use exn::ResultExt;
use rustix::fs::{Mode, OFlags};

use super::Repo;
use crate::error::{Error, Result};

/// The packs of pushes that were not published, by their paths without an ending.
pub(crate) struct Fresh {
    /// Those that were there.
    pub before: BTreeSet<Utf8PathBuf>,
    /// Those that came now and were not there.
    pub came: BTreeSet<Utf8PathBuf>,
}

impl Repo {
    /// The ending of the mark beside a pack that came since `main` last moved.
    pub(super) const FRESH: &'static str = "fresh";

    /// How many bytes its packs hold, but for those the next push may do without.
    pub(crate) fn bytes(&self) -> Result<u64> {
        let count = || {
            let mut bytes = 0;
            let fresh = self.fresh()?;
            for entry in self.packs().read_dir_utf8()? {
                let entry = entry?;
                if !fresh.contains(&entry.path().with_extension("")) {
                    bytes += entry.metadata()?.len();
                }
            }
            Ok::<_, std::io::Error>(bytes)
        };
        count().or_raise(|| Error::Repo)
    }

    /// The packs that came since `main` last moved, by their paths without an ending. A client sends what `main` does
    /// not have, so one push that was not published is of no use to the next.
    pub(super) fn fresh(&self) -> std::io::Result<BTreeSet<Utf8PathBuf>> {
        let mut fresh = BTreeSet::new();
        for entry in self.packs().read_dir_utf8()? {
            let path = entry?.into_path();
            if path.extension() == Some(Self::FRESH) {
                fresh.insert(path.with_extension(""));
            }
        }
        Ok(fresh)
    }

    /// How many bytes came in, the index with them.
    pub(crate) fn brought(&self) -> Result<u64> {
        let count = || {
            let came = self.incoming.join("pack").read_dir_utf8()?;
            came.map(|entry| Ok(entry?.metadata()?.len())).sum::<std::io::Result<u64>>()
        };
        count().or_raise(|| Error::Repo)
    }

    /// Takes the pack that came in, of so many bytes at `most` with its index, and says which are here that `main` never came to need.
    ///
    /// # Errors
    /// When it cannot, or something else came: whoever wrote it may have been taken over by what it read.
    pub(crate) fn settle(&self, most: u64) -> Result<Fresh> {
        let settled = || {
            let pack = self.came("pack", most)?;
            let left = pack.as_ref().map_or(0, |(_, _, len)| most.saturating_sub(*len));
            // An index says that its pack is there, so the pack goes first.
            let files = [pack, self.came("idx", left)?];
            self.keep(files.into_iter().flatten())
        };
        settled().or_raise(|| Error::Repo)
    }

    /// The one file with this ending that came, if any, and how long it is. It is opened as what it is: a link would lead this
    /// side, which may read more than who wrote it, to what is not theirs.
    fn came(&self, ending: &str, most: u64) -> std::io::Result<Option<(String, File, u64)>> {
        let mut found = None;
        for entry in self.incoming.join("pack").read_dir_utf8()? {
            let entry = entry?;
            if entry.path().extension() == Some(ending) && found.replace(entry).is_some() {
                return Err(ErrorKind::InvalidData.into());
            }
        }
        let Some(entry) = found else { return Ok(None) };
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let file = File::from(rustix::fs::open(entry.path().as_std_path(), flags, Mode::empty())?);
        let there = file.metadata()?;
        if !there.is_file() || there.len() > most {
            return Err(ErrorKind::InvalidData.into());
        }
        Ok(Some((entry.file_name().to_owned(), file, there.len())))
    }

    /// Copies what came, for the packs may be on another disk.
    fn keep(&self, files: impl Iterator<Item = (String, File, u64)>) -> std::io::Result<Fresh> {
        let (mut before, mut came) = (self.fresh()?, BTreeSet::new());
        for (name, file, len) in files {
            let settled = self.packs().join(name);
            // The same push again brings the same pack, which may be one that is published.
            if settled.extension() == Some("pack") && !settled.exists() {
                std::fs::write(settled.with_extension(Self::FRESH), "")?;
                came.insert(settled.with_extension(""));
            }
            before.remove(&settled.with_extension(""));
            let mut copy = whole::written(&settled, b"")?;
            std::io::copy(&mut file.take(len), copy.as_file_mut())?;
            // A ref will need it, and must not outlast it in a power cut.
            copy.as_file().sync_all()?;
            copy.persist(settled)?;
        }
        File::open(self.packs())?.sync_all()?;
        Self::emptied(&self.incoming)?;
        Ok(Fresh { before, came })
    }

    /// Deletes packs that nothing here needs any more.
    pub(crate) fn discard(packs: &BTreeSet<Utf8PathBuf>) -> Result<()> {
        let gone = || {
            // The mark goes last, so that what is left of it by a stop is deleted another time.
            for pack in packs {
                for ending in ["idx", "pack", Self::FRESH] {
                    Self::absent(std::fs::remove_file(pack.with_extension(ending)))?;
                }
            }
            Ok::<_, std::io::Error>(())
        };
        gone().or_raise(|| Error::Repo)
    }
}
