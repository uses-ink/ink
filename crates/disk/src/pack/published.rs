use std::fs::File;
use std::io::ErrorKind;
use std::sync::Arc;
use std::time::SystemTime;

use camino::{Utf8Path, Utf8PathBuf};
use exn::{OptionExt, ResultExt};
use model::{Account, Codec, Hash, Route};

use super::{Boot, Item, List, Pack, Sight, Stretch};
use crate::error::Error;

/// The site in a [`Pack`], to be served. It can be read as long as this is there, also once another took its
/// place.
#[derive(Debug)]
pub struct Published {
    pub(super) path: Utf8PathBuf,
    pub(super) list: List,
    pub(super) pack: Arc<File>,
}

impl Published {
    /// The site in `folder` as it is now; `None` when there is none, or none that lasted from before `boot`.
    ///
    /// # Errors
    /// When it cannot be read.
    pub fn open(folder: &Utf8Path, boot: Option<&Boot>) -> exn::Result<Option<Arc<Self>>, Error> {
        Sight::of(folder, boot)?.map_or(Ok(None), |sight| sight.site())
    }

    /// What made it beside its folder, as whoever [put it there](Pack::by) said.
    #[must_use]
    pub fn by(&self) -> Option<Hash> {
        self.list.by
    }

    /// The account a search for its name finds.
    #[must_use]
    pub fn account(&self) -> Option<&Account> {
        self.list.account.as_ref()
    }

    /// What the site has at a route.
    #[must_use]
    pub fn get(&self, route: &Route) -> Option<&Item> {
        self.list.files.get(route)
    }

    /// A file of it, or its copy in `codec`, to be read; `None` when there is no such copy.
    #[must_use]
    pub fn stretch(&self, item: &Item, codec: Option<Codec>) -> Option<Stretch> {
        let span = codec.map_or(Some(&item.whole), |codec| item.copies.get(&codec))?;
        Some(Stretch::new(&self.pack, *span))
    }

    /// All there is at a route.
    ///
    /// # Errors
    /// When nothing is there, or it cannot be read.
    pub fn read(&self, route: &Route) -> exn::Result<Vec<u8>, Error> {
        let missing = || Error::Missing { path: route.as_str().into() };
        let mut whole = self.get(route).and_then(|item| self.stretch(item, None)).ok_or_raise(missing)?;
        whole.next(usize::MAX).or_raise(|| self.unread())
    }

    /// Why a file of this site was not read.
    #[must_use]
    pub fn unread(&self) -> Error {
        Error::Read { path: self.path.clone() }
    }

    /// When the site in `folder` was last changed; `None` when there is none.
    ///
    /// # Errors
    /// When that cannot be read.
    pub fn made(folder: &Utf8Path) -> exn::Result<Option<SystemTime>, Error> {
        let path = folder.join(Pack::NAME);
        match std::fs::metadata(&path).and_then(|pack| pack.modified()) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            made => made.map(Some).or_raise(|| Error::Read { path }),
        }
    }
}
