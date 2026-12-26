use std::time::SystemTime;

use camino::Utf8Path;
use exn::ResultExt;
use ink_server::Error;
use jiff::Timestamp;

use super::run::section::{Backup, Disk, Writer};

/// The room on the disk the server's folder is on, and how many writers it has for.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Space {
    /// Bytes the server may still write.
    pub free: u64,
    /// Bytes of the whole disk.
    pub total: u64,
    /// Bytes it takes nothing more below.
    pub spare: u64,
    /// The most bytes one writer can come to fill.
    pub each: u64,
    /// How many more writers could each fill that.
    pub writers: u64,
}

impl Space {
    /// Of the disk `folder` is on, or would be.
    pub fn of(folder: &Utf8Path, writer: &Writer, disk: &Disk) -> exn::Result<Self, Error> {
        let there = folder.ancestors().find(|path| path.exists()).unwrap_or(Utf8Path::new("."));
        let stat = rustix::fs::statvfs(there.as_std_path()).map_err(std::io::Error::from);
        let stat = stat.or_raise(|| Error::Keep { path: there.to_owned() })?;
        let free = stat.f_bavail.saturating_mul(stat.f_frsize);
        let total = stat.f_blocks.saturating_mul(stat.f_frsize);
        let each = Self::worst(writer);
        let writers = free.saturating_sub(disk.spare.0) / each.max(1);
        Ok(Self { free, total, spare: disk.spare.0, each, writers })
    }

    /// A folder, what it was before the last change and the changes before that, each as large at most, then the
    /// site, the pictures and the repository.
    fn worst(writer: &Writer) -> u64 {
        let folders = writer.folder.0.saturating_mul(3);
        [writer.site.0, writer.cache.0, writer.repo.0].into_iter().fold(folders, u64::saturating_add)
    }
}

/// When the last backup was, as the file it touches says.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Last {
    pub at: Option<Timestamp>,
    /// Whether there is none, or it is older than a backup may be.
    pub old: bool,
}

impl Last {
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn of(backup: &Backup) -> Self {
        let touched = std::fs::metadata(&backup.mark).and_then(|mark| mark.modified()).ok();
        let age = touched.map(|at| SystemTime::now().duration_since(at).unwrap_or_default());
        let at = touched.and_then(|at| Timestamp::try_from(at).ok());
        Self { at, old: age.is_none_or(|age| age > backup.age.0) }
    }
}
