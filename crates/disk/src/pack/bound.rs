use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt as _;

use camino::Utf8Path;
use exn::ResultExt;
use model::Codec;
use strum::VariantArray as _;

use super::{List, Pack};
use crate::error::Error;

/// How much a pack may take, and what may lie beside it.
impl Pack {
    /// How much more than twice the site it may hold before it is written anew: small sites are not worth the work.
    pub(super) const SLACK: u64 = 1 << 20;

    /// The most bytes its file may hold once a site is settled in it.
    pub(super) fn room(list: &List) -> u64 {
        list.live().saturating_mul(2).saturating_add(Self::SLACK)
    }

    /// Deletes all in `folder` but the site there. For when nobody writes to it.
    ///
    /// # Errors
    /// When something cannot be deleted.
    pub fn trim(folder: &Utf8Path) -> std::io::Result<()> {
        let entries = match folder.read_dir() {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            if entry.file_name() == Self::NAME {
                continue;
            }
            if entry.file_type()?.is_dir() {
                std::fs::remove_dir_all(entry.path())?;
            } else {
                std::fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }

    /// The most bytes the file of a site of `output` bytes can come to: a site with its copies, as much again that is no
    /// longer in it, and the one after, each with a list and a record that are no longer than a list may be.
    #[must_use]
    pub const fn most(output: u64) -> u64 {
        let site = output.saturating_mul(1 + Codec::VARIANTS.len() as u64).saturating_add(2 * List::MOST);
        site.saturating_mul(3).saturating_add(Self::SLACK)
    }

    /// Writes it anew when it holds more than a settled one may, which is of builds that stopped halfway: each leaves some.
    pub(super) fn lighten(&mut self) -> exn::Result<(), Error> {
        let len = self.file.metadata().or_raise(|| Error::Read { path: self.path() })?.len();
        if self.placed && len > Self::room(&self.list).saturating_add(List::MOST) {
            // It is written and synced whole, which the site was not before: and the last safe one goes with the old file.
            self.anew(List { safe: true, ..self.list.clone() })?;
        }
        Ok(())
    }

    /// Makes sure that the file at its path is this one still: what is written to one that was deleted, nobody sees.
    pub(super) fn stands(&self) -> exn::Result<(), Error> {
        let path = self.path();
        let read = || Error::Read { path: path.clone() };
        let (own, there) = (self.file.metadata().or_raise(read)?, std::fs::metadata(&path).or_raise(read)?);
        if (own.dev(), own.ino()) != (there.dev(), there.ino()) {
            exn::bail!(Error::Garbled { path });
        }
        Ok(())
    }
}
