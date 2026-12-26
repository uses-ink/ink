use std::collections::BTreeSet;
use std::io::ErrorKind;

use camino::Utf8PathBuf;
use exn::ResultExt;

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

    /// Takes the pack that came in, and says which are here that `main` never came to need.
    pub(crate) fn settle(&self) -> Result<Fresh> {
        let moved = || {
            let (mut before, mut came) = (self.fresh()?, BTreeSet::new());
            let mut files: Vec<Utf8PathBuf> = Vec::new();
            for entry in self.incoming().join("pack").read_dir_utf8()? {
                files.push(entry?.into_path());
            }
            // A ref will need them, and must not outlast them in a power cut.
            for file in &files {
                std::fs::File::open(file)?.sync_all()?;
            }
            // An index says that its pack is there, so the pack goes first.
            files.sort_by_key(|file| file.extension() == Some("idx"));
            for file in files {
                let settled = self.packs().join(file.file_name().ok_or(ErrorKind::InvalidInput)?);
                // The same push again brings the same pack, which may be one that is published.
                if settled.extension() == Some("pack") && !settled.exists() {
                    std::fs::write(settled.with_extension(Self::FRESH), "")?;
                    came.insert(settled.with_extension(""));
                }
                before.remove(&settled.with_extension(""));
                std::fs::rename(file, settled)?;
            }
            std::fs::File::open(self.packs())?.sync_all()?;
            Ok::<_, std::io::Error>(Fresh { before, came })
        };
        moved().or_raise(|| Error::Repo)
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
