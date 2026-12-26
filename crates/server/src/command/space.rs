use std::time::SystemTime;

use camino::Utf8Path;
use exn::{OptionExt as _, ResultExt as _};
use ink_server::{Error, Layout};
use jiff::Timestamp;
use procfs::process::Process;
use rustix::fs::{AtFlags, CWD, StatxFlags, statx};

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
    /// Of the disk the server's folder is on, and of the one builds write to when that is another.
    pub fn of(layout: &Layout, writer: &Writer, disk: &Disk) -> exn::Result<(Self, Option<Self>), Error> {
        let (root, builds) = (Self::there(layout.root()), layout.builds());
        let builds = Self::there(&builds);
        // A folder, what it was before the last change and the changes before that, each as large at most, and the repository.
        let sent = writer.folder.0.saturating_mul(3).saturating_add(writer.repo.0);
        let built = writer.site.0.saturating_add(writer.cache.0);
        if Self::disk(root)? == Self::disk(builds)? {
            return Ok((Self::on(root, sent.saturating_add(built), disk.spare.0)?, None));
        }
        Ok((Self::on(root, sent, disk.spare.0)?, Some(Self::on(builds, built, 0)?)))
    }

    fn there(folder: &Utf8Path) -> &Utf8Path {
        folder.ancestors().find(|path| path.exists()).unwrap_or(Utf8Path::new("."))
    }

    /// The number of the file system a path is on. A volume of btrfs has a number of its own for its files and shares its
    /// room, so it is the mount that is asked.
    fn disk(path: &Utf8Path) -> exn::Result<String, Error> {
        let failed = || Error::Keep { path: path.to_owned() };
        let there = statx(CWD, path.as_std_path(), AtFlags::empty(), StatxFlags::MNT_ID);
        let mount = there.map_err(std::io::Error::from).or_raise(failed)?.stx_mnt_id;
        let mounts = Process::myself().and_then(|own| own.mountinfo()).or_raise(failed)?;
        let mount = mounts.into_iter().find(|one| u64::try_from(one.mnt_id).is_ok_and(|id| id == mount));
        mount.map(|one| one.majmin).ok_or_raise(failed)
    }

    fn on(there: &Utf8Path, each: u64, spare: u64) -> exn::Result<Self, Error> {
        let stat = rustix::fs::statvfs(there.as_std_path()).map_err(std::io::Error::from);
        let stat = stat.or_raise(|| Error::Keep { path: there.to_owned() })?;
        let free = stat.f_bavail.saturating_mul(stat.f_frsize);
        let total = stat.f_blocks.saturating_mul(stat.f_frsize);
        Ok(Self { free, total, spare, each, writers: free.saturating_sub(spare) / each.max(1) })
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
