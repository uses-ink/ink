use std::io::Result;
#[cfg(target_os = "linux")]
use std::path::Path;

use tempfile::TempDir;

/// The folder that the tests make theirs in: one in memory, for they sync thousands of small files, and each sync waits
/// for the disk. It goes with all in it, also what a test that was killed left there.
pub struct Scratch;

#[cfg(target_os = "linux")]
impl Scratch {
    /// Where Linux keeps files in memory.
    const MEMORY: &str = "/dev/shm";
    /// Room for all tests at once and what the linker puts beside them. A container often has 64 MB.
    const LEAST: u64 = 2 << 30;

    /// One in memory; none where there is no such place, or too little room in it, and the disk has to do.
    pub fn made() -> Result<Option<TempDir>> {
        Self::within(Path::new(Self::MEMORY), Self::LEAST)
    }

    fn within(memory: &Path, least: u64) -> Result<Option<TempDir>> {
        if !memory.is_dir() {
            return Ok(None);
        }
        let there = rustix::fs::statvfs(memory)?;
        let room = there.f_bavail.saturating_mul(there.f_frsize);
        (room >= least).then(|| tempfile::Builder::new().prefix("ink-").tempdir_in(memory)).transpose()
    }
}

/// `/dev/shm` is Linux's: elsewhere the tests' files are on the disk.
#[cfg(not(target_os = "linux"))]
impl Scratch {
    #[expect(clippy::unnecessary_wraps, reason = "one signature on every system")]
    pub fn made() -> Result<Option<TempDir>> {
        Ok(None)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::Scratch;

    #[test]
    fn too_little_room_or_no_such_place_leaves_the_disk() {
        let place = tempfile::tempdir().unwrap();
        let made = Scratch::within(place.path(), 0).unwrap().unwrap();
        assert!(made.path().starts_with(place.path()));
        assert!(Scratch::within(place.path(), u64::MAX).unwrap().is_none());
        assert!(Scratch::within(&place.path().join("none"), 0).unwrap().is_none());
    }
}
