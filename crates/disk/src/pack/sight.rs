use std::fs::{File, Metadata};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt as _;
use std::sync::Arc;

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::ambient_authority;
use cap_std::fs::{Dir, OpenOptions, OpenOptionsExt as _};
use exn::ResultExt;
use rustix::fs::OFlags;

use super::head::{Head, Read};
use super::{Boot, Pack, Published};
use crate::error::Error;

/// What was found where a site is, and whether it is so still. Also when it was no site: a list may be long, and nobody can
/// have it read again and again by asking for what it does not give.
#[derive(Debug)]
pub struct Sight {
    path: Utf8PathBuf,
    /// Open as long as this is there, so that no other file gets its number meanwhile.
    pack: Arc<File>,
    /// Its device and number there.
    number: (u64, u64),
    head: Option<Head>,
    found: Found,
    /// Whether the site is an older one than was last put there.
    behind: bool,
}

#[derive(Debug)]
enum Found {
    Site(Arc<Published>),
    /// One that was not safe on the disk when the system stopped.
    Lost,
    /// No list that this ink can read.
    Garbled,
}

impl Sight {
    /// Looks at the site in `folder`; `None` when nothing is there. `boot` is when this system was started.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn of(folder: &Utf8Path, boot: Option<&Boot>) -> exn::Result<Option<Self>, Error> {
        let path = folder.join(Pack::NAME);
        let read = || Error::Read { path: path.clone() };
        let mut how = OpenOptions::new();
        // Or a pipe in its place would hold up whoever opens it.
        how.read(true).custom_flags(OFlags::NONBLOCK.bits().cast_signed());
        // From the folder itself, so that a link in it leads nowhere outside.
        let opened = Dir::open_ambient_dir(folder, ambient_authority()).and_then(|dir| dir.open_with(Pack::NAME, &how));
        let pack = match opened {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            opened => opened.or_raise(read)?.into_std(),
        };
        let is = pack.metadata().or_raise(read)?;
        let Read { head, list, behind } =
            if is.is_file() { Head::list(&pack, boot).or_raise(read)? } else { Read::default() };
        let behind = behind.is_some();
        let pack = Arc::new(pack);
        let found = match list {
            Some(list) if list.holds(boot) => {
                Found::Site(Arc::new(Published { path: path.clone(), list, pack: Arc::clone(&pack) }))
            }
            Some(_) => Found::Lost,
            None => Found::Garbled,
        };
        Ok(Some(Self { path, pack, number: Self::number(&is), head, found, behind }))
    }

    /// Whether there may be anything to look at in `folder`.
    #[must_use]
    pub fn any(folder: &Utf8Path) -> bool {
        let there = folder.join(Pack::NAME).symlink_metadata();
        there.err().is_none_or(|error| error.kind() != ErrorKind::NotFound)
    }

    fn number(is: &Metadata) -> (u64, u64) {
        (is.dev(), is.ino())
    }

    /// Whether the same is there still.
    #[must_use]
    pub fn current(&self) -> bool {
        std::fs::metadata(&self.path).is_ok_and(|there| Self::number(&there) == self.number)
            && (self.head.is_none() || Head::of(&self.pack).is_ok_and(|head| head == self.head))
    }

    /// Whether what was last put there is what is served: else it is to be built again.
    #[must_use]
    pub fn sound(&self) -> bool {
        matches!(self.found, Found::Site(_)) && !self.behind
    }

    /// Whether the site was put there by the system as it runs now, so that no stop of it took a later one away. Nobody knows on a system
    /// that does not say which run this is.
    #[must_use]
    pub fn since(&self, boot: Option<&Boot>) -> bool {
        boot.is_some() && matches!(&self.found, Found::Site(site) if site.list.boot.as_ref() == boot)
    }

    /// Whether the site is safe on the disk.
    #[must_use]
    pub fn safe(&self) -> bool {
        matches!(&self.found, Found::Site(site) if site.list.safe)
    }

    /// The site; `None` when it did not outlast the last stop of the system.
    ///
    /// # Errors
    /// When what is there is no site.
    pub fn site(&self) -> exn::Result<Option<Arc<Published>>, Error> {
        match &self.found {
            Found::Site(site) => Ok(Some(Arc::clone(site))),
            Found::Lost => Ok(None),
            Found::Garbled => exn::bail!(Error::Garbled { path: self.path.clone() }),
        }
    }
}
