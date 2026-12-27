//! What a text may take from the folder.

use std::collections::BTreeSet;

use model::{Address, Path, Place};
use url::Url;

use crate::markdown::Ref;

/// One thing a text shows or links to that may be a file of the folder. A text has each once, found as it is read:
/// every page is asked for them at every build, also of one where another page changed.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mention {
    /// A file or folder of it, and whether it is shown as a picture.
    Path(Path, bool),
    /// Every picture that lies in this folder; `None` is the whole site's.
    Album(Option<Path>),
    /// A whole address, which may be one of this site.
    Web(Url),
}

impl Mention {
    /// Those of a text whose links point at `refs`, on a site at `address`.
    pub fn all(refs: &[Ref], address: &Address) -> Vec<Self> {
        let each: BTreeSet<Self> = refs.iter().filter_map(|target| Self::of(target, address)).collect();
        each.into_iter().collect()
    }

    fn of(target: &Ref, address: &Address) -> Option<Self> {
        match target {
            // A link without words leads where it did.
            Ref::Silent(within, _) => Self::of(within, address),
            Ref::Local { to, shown, .. } => match to.place.as_ref()? {
                Place::At(path) => Some(Self::Path(path.clone(), *shown)),
                Place::Root => None,
            },
            Ref::Album { folder, lone: true, .. } => match folder.place.as_ref()? {
                Place::At(path) => Some(Self::Album(Some(path.clone()))),
                Place::Root => Some(Self::Album(None)),
            },
            Ref::Web(url) => address.parsed(url.as_str()).map(Self::Web),
            Ref::Album { .. } | Ref::Here(..) | Ref::Gone => None,
        }
    }
}
