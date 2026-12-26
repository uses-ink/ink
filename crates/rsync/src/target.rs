use disk::Inbox;
use model::{Path, PathError, Place};

use crate::error::{Error, Result};
use crate::list::{Entry, Kind};

/// Where the files of the list go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Into this folder, each by its name.
    Into(Place),
    /// The one file there is, to this path.
    As(Path),
}

impl Target {
    /// Reads where a client wants its files, as rsync does: a single file takes the name given, unless a folder is
    /// there or the name ends in a slash.
    pub fn read(to: &str, list: &[Entry], inbox: &Inbox) -> Result<Self> {
        let place = Place::shell(to).map_err(Error::Place)?;
        let Place::At(path) = &place else { return Ok(Self::Into(place)) };
        let single = matches!(list, [Entry { kind: Kind::File, .. }]) && !to.ends_with('/');
        match inbox.find(&place) {
            Ok(found) if !found.folder && !single => {
                exn::bail!(Error::File { path: path.clone() })
            }
            Ok(found) if found.folder => Ok(Self::Into(place)),
            _ if single => Ok(Self::As(path.clone())),
            _ => Ok(Self::Into(place)),
        }
    }

    /// Whether it all goes to the top of the writer's folder: no folder was named for it.
    pub fn rooted(&self) -> bool {
        matches!(self, Self::Into(Place::Root))
    }

    /// Where something of the list goes.
    pub fn place(&self, entry: &Entry) -> std::result::Result<Place, PathError> {
        match self {
            Self::As(path) => Ok(Place::At(path.clone())),
            Self::Into(folder) if entry.is_top() => Ok(folder.clone()),
            Self::Into(folder) => {
                let name = str::from_utf8(&entry.name).map_err(|_| PathError::Character)?;
                Ok(Place::At(folder.under(&name.parse()?)))
            }
        }
    }
}
