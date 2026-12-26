use std::io::Write as _;

use camino::Utf8PathBuf;
use clap::Args;
use etcetera::BaseStrategy as _;
use exn::{IteratorExt as _, OptionExt, ResultExt};
use model::Size;
use store::{Disk, Shelf, Space};

use crate::Failure;
use crate::error::Error;

/// Where ink keeps what is slow to make, so the next build of any folder on this machine finds it.
#[derive(Debug, Clone, Args)]
#[command(next_help_heading = "Cache")]
pub struct Keep {
    /// Where pictures are kept between builds [default: ink in your cache folder].
    #[arg(long, value_name = "FOLDER")]
    cache: Option<Utf8PathBuf>,
    /// The most to keep there; what was not used for longest goes first.
    #[arg(skip = Self::MOST)]
    pub most: Size,
}

impl Keep {
    /// What is kept on a writer's own machine.
    pub const MOST: Size = Size(2 << 30);

    /// The folder of the cache.
    pub fn root(&self) -> exn::Result<Utf8PathBuf, Error> {
        if let Some(root) = &self.cache {
            return Ok(root.clone());
        }
        let folders = etcetera::choose_base_strategy().or_raise(|| Error::Cache)?;
        Utf8PathBuf::from_path_buf(folders.cache_dir().join("ink")).ok().ok_or_raise(|| Error::Cache)
    }

    /// Opens the cache, no larger than it may be.
    pub fn open(&self) -> exn::Result<Shelf<Disk>, Error> {
        let kept = Shelf::new(Disk::new(self.root()?), Space::Public);
        // The last build may have been stopped before it could.
        self.tidy(&kept);
        Ok(kept)
    }

    /// Brings the cache back under its size, and says what went wrong with it since the last time, once.
    pub fn tidy(&self, kept: &Shelf<Disk>) {
        if let Some((trouble, more)) = Self::told(kept, self.sweep(kept)) {
            Failure::of(&trouble).warn();
            if more > 0 {
                let _ = writeln!(anstream::stderr(), "and {more} more times");
            }
        }
    }

    /// The same, when anything was put there after `made` things were: a sweep looks at all there is. Gives back what
    /// went wrong.
    pub fn swept(&self, kept: &Shelf<Disk>, made: u64) -> Option<exn::Exn<Error>> {
        let swept = (kept.made() > made).then(|| self.sweep(kept)).flatten();
        Self::told(kept, swept).map(|(trouble, _)| trouble)
    }

    fn sweep(&self, kept: &Shelf<Disk>) -> Option<exn::Exn<store::Error>> {
        kept.store().sweep(self.most.0).err()
    }

    /// What went wrong with the cache since the last time, and how many times more: one full disk fails every write
    /// alike, so a few tell enough.
    fn told(kept: &Shelf<Disk>, swept: Option<exn::Exn<store::Error>>) -> Option<(exn::Exn<Error>, usize)> {
        let mut troubles = kept.troubles().into_iter().chain(swept);
        let told: Vec<_> = troubles.by_ref().take(3).collect();
        (!told.is_empty()).then(|| (told.into_iter().raise(Error::Cache), troubles.count()))
    }
}
