use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::time::SystemTime;

use cap_std::fs::{OpenOptions, OpenOptionsExt as _};
use exn::ResultExt as _;
use model::{Path, Place};
use rustix::fs::OFlags;

use super::{Found, Inbox};
use crate::error::Error;

/// What is in it, which changes nothing.
impl Inbox {
    /// What is at a place.
    ///
    /// # Errors
    /// When nothing is, or it cannot be read.
    pub fn find(&self, place: &Place) -> exn::Result<Found, Error> {
        let found = match place {
            Place::Root => self.files().dir_metadata(),
            Place::At(path) => self.files().metadata(path.as_str()),
        };
        found.map(|found| Found::of(&found)).map_err(|error| Self::unread(place, error))
    }

    /// The names in a folder, in order, and what each is.
    ///
    /// # Errors
    /// When there is no such folder, or it cannot be read.
    pub fn list(&self, place: &Place) -> exn::Result<Vec<(String, Found)>, Error> {
        let entries = match place {
            Place::Root => self.files().entries(),
            Place::At(path) => self.files().read_dir(path.as_str()),
        };
        let unread = |error| Self::unread(place, error);
        let mut list = Vec::new();
        for entry in entries.map_err(unread)? {
            let entry = entry.map_err(unread)?;
            // Only an operator can have put another name there, and no writer could ask for it.
            let Ok(name) = entry.file_name().into_string() else { continue };
            match entry.metadata() {
                Ok(found) => list.push((name, Found::of(&found))),
                // Deleted since the folder was read.
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(unread(error)),
            }
        }
        list.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(list)
    }

    /// Everything in it, and what each is.
    ///
    /// # Errors
    /// When a part of it cannot be read.
    pub fn all(&self) -> exn::Result<BTreeMap<Path, Found>, Error> {
        self.walk(Place::Root)
    }

    /// Everything under a folder, with the size and date of each, which another save changes.
    ///
    /// # Errors
    /// When a part of it cannot be read.
    pub fn under(&self, folder: &Path) -> exn::Result<BTreeMap<Path, Found>, Error> {
        self.walk(Place::At(folder.clone()))
    }

    fn walk(&self, from: Place) -> exn::Result<BTreeMap<Path, Found>, Error> {
        let (mut all, mut left) = (BTreeMap::new(), vec![from]);
        while let Some(folder) = left.pop() {
            for (name, found) in self.list(&folder)? {
                // A name no writer could have given is none they could ask for.
                let Ok(path) = folder.inside(&name) else { continue };
                if found.folder {
                    left.push(Place::At(path.clone()));
                }
                all.insert(path, found);
            }
        }
        Ok(all)
    }

    /// Opens a file to read.
    ///
    /// # Errors
    /// When it is not there, or is no file.
    pub fn read(&self, path: &Path) -> exn::Result<std::fs::File, Error> {
        let place = Place::At(path.clone());
        // Or a pipe the host put there would hold up whoever opens it, and with them an undo and all that waits for that.
        let how = OpenOptions::new().read(true).custom_flags(OFlags::NONBLOCK.bits().cast_signed()).clone();
        let file = self.files().open_with(path.as_str(), &how).map_err(|error| Self::unread(&place, error))?;
        let found = file.metadata().map_err(|error| Self::unread(&place, error))?;
        if found.is_dir() {
            exn::bail!(Error::Folder { path: path.as_str().into() });
        }
        if !found.is_file() {
            return Err(Self::unread(&place, std::io::Error::other("it is neither a file nor a folder")));
        }
        Ok(file.into_std())
    }

    /// Says when a file last changed, for a client that goes by that to see what is new. It is no change to a site.
    ///
    /// # Errors
    /// When it is not there, or is no file.
    pub fn date(&self, path: &Path, changed: SystemTime) -> exn::Result<(), Error> {
        let file = self.read(path)?;
        let dated = file.set_modified(changed).and_then(|()| file.sync_all());
        dated.or_raise(|| Error::Write { path: path.as_str().into() })
    }

    pub(super) fn unread(place: &Place, error: std::io::Error) -> exn::Exn<Error> {
        let path = match place {
            Place::Root => Self::ROOT.into(),
            Place::At(path) => path.as_str().into(),
        };
        let says = match error.kind() {
            // A file stands where one of the folders above it would be, or no disk has room for such a name.
            ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename => Error::Missing { path },
            _ => Error::Read { path },
        };
        exn::Exn::new(error).raise(says)
    }
}
