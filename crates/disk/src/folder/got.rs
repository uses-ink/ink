use std::io::{Read as _, Result};
use std::sync::atomic::{AtomicU64, Ordering};

use camino::Utf8Path;
use cap_std::fs::{Dir, OpenOptions, OpenOptionsExt as _};
use rustix::fs::OFlags;
use rustix::io::Errno;
use site::Blob;

use super::seen::Stamp;

/// What was found where a file was when its folder was listed.
pub enum Got {
    /// The file, with its stamp when a change made since would show.
    Blob(Option<Stamp>, Blob),
    /// A link.
    Link,
    /// Neither a file nor a link.
    Other,
    /// A file of so many bytes, more than one may have.
    Big(u64),
    /// A file, and those read before it left no room for it.
    Full,
}

impl Got {
    /// Reads what is at `path` now, when it has less than `most` bytes and no more than are `left` for all.
    pub fn read(dir: &Dir, path: &Utf8Path, most: u64, left: &AtomicU64) -> Result<Self> {
        // Without waiting or following, or a pipe put in the file's place would hold ink up and a link lead away.
        let how = OFlags::NONBLOCK | OFlags::NOFOLLOW;
        let flags = OpenOptions::new().read(true).custom_flags(how.bits().cast_signed()).clone();
        let file = match dir.open_with(path, &flags) {
            Err(error) if Errno::from_io_error(&error) == Some(Errno::LOOP) => return Ok(Self::Link),
            opened => opened?,
        };
        let found = file.metadata()?;
        if !found.is_file() {
            return Ok(Self::Other);
        }
        if found.len() >= most {
            return Ok(Self::Big(found.len()));
        }
        // Taken before it is read: all that read at once hold no more than the folder may.
        let fits = left.try_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(found.len()));
        if fits.is_err() {
            return Ok(Self::Full);
        }
        let stamp = Some(Stamp::of(&found)).filter(|stamp| stamp.settled());
        // The file may grow while it is read, so the limit holds here too.
        let size = usize::try_from(found.len()).unwrap_or(0).saturating_add(1);
        let mut bytes = Vec::with_capacity(size);
        file.take(most).read_to_end(&mut bytes)?;
        Ok(Self::Blob(stamp, Blob::from(bytes)))
    }
}
