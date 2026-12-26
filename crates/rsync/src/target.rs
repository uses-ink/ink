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

    /// The folder all of it is in, when that is new at the top of the writer's: the slash after its name may have been
    /// forgotten.
    pub fn wrapped(&self, list: &[Entry], inbox: &Inbox) -> Option<Path> {
        let Self::Into(Place::Root) = self else { return None };
        let mut tops = list.iter().filter(|entry| !entry.name.contains(&b'/'));
        let top = tops.next().filter(|top| top.kind == Kind::Folder && !top.is_top())?;
        let Ok(Place::At(path)) = self.place(top) else { return None };
        (tops.next().is_none() && inbox.find(&Place::At(path.clone())).is_err()).then_some(path)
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
