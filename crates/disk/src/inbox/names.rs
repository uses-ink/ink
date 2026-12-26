use std::collections::BTreeSet;
use std::io::{self, ErrorKind};
use std::sync::{Mutex, MutexGuard, PoisonError};

use cap_std::fs::Dir;
use model::{Path, Place};

use crate::listed::Listed as _;

/// The folders in which a name came, went or changed since all names were last safe on the disk. A file is written out
/// before it gets its name, and the name is not: a power cut could still take it back.
#[derive(Debug, Default)]
pub struct Names {
    changed: Mutex<BTreeSet<Place>>,
    /// Held by who waits for the names to be on the disk.
    turn: Mutex<()>,
}

impl Names {
    /// To be held from taking the names until they are settled, or one who comes meanwhile would find none left to wait
    /// for and go on too soon.
    pub fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The name at `path` is about to change.
    pub fn change(&self, path: &Path) {
        self.lock().insert(path.parent().map_or(Place::Root, Place::At));
    }

    /// Every name in these folders is another now.
    pub fn renew(&self, folders: BTreeSet<Place>) {
        *self.lock() = folders;
    }

    /// The folder `files` is and all in it.
    pub fn within(files: &Dir) -> io::Result<BTreeSet<Place>> {
        let (mut all, mut left) = (BTreeSet::new(), vec![(Place::Root, files.try_clone()?)]);
        while let Some((place, folder)) = left.pop() {
            for entry in folder.entries()? {
                let entry = entry?;
                // A name no writer could have given came with none of their changes.
                if entry.what()?.is_dir()
                    && let Some(Ok(path)) = entry.file_name().to_str().map(|name| place.inside(name))
                {
                    left.push((Place::At(path), entry.open_dir()?));
                }
            }
            all.insert(place);
        }
        Ok(all)
    }

    /// Those that changed until now, to be [settled](Self::settle). Nothing may be changing meanwhile: a name that is
    /// taken before it changed is settled as it was.
    pub fn take(&self) -> BTreeSet<Place> {
        std::mem::take(&mut *self.lock())
    }

    /// Waits until the names in these folders of `files` are safe on the disk. When that failed, they are taken again
    /// the next time.
    pub fn settle(&self, folders: BTreeSet<Place>, files: &Dir) -> io::Result<()> {
        let settled = folders.iter().try_for_each(|folder| Self::sync(files, folder));
        if settled.is_err() {
            self.lock().extend(folders);
        }
        settled
    }

    fn sync(files: &Dir, folder: &Place) -> io::Result<()> {
        let place = match folder {
            Place::Root => ".",
            Place::At(path) => path.as_str(),
        };
        // As a file: the handle of a `Dir` is one the system does not sync.
        match files.open(place) {
            Ok(folder) => folder.sync_all(),
            // Deleted or moved since, which changed a name in the folder above it.
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn lock(&self) -> MutexGuard<'_, BTreeSet<Place>> {
        self.changed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use cap_std::ambient_authority;
    use cap_std::fs::Dir;
    use model::Place;

    use super::Names;

    #[test]
    fn a_folder_that_is_gone_is_passed_over_and_one_that_cannot_be_opened_is_kept_for_the_next_time() {
        let temp = tempfile::tempdir().unwrap();
        let files = Dir::open_ambient_dir(temp.path(), ambient_authority()).unwrap();
        let names = Names::default();
        for path in ["a.md", "notes/b.md", "gone/c.md"] {
            names.change(&path.parse().unwrap());
        }
        files.create_dir("notes").unwrap();
        names.settle(names.take(), &files).unwrap();
        assert!(names.lock().is_empty());

        // A link that leads out is refused, which is no reason to forget it.
        files.symlink("..", "out").unwrap();
        names.change(&"out/d.md".parse().unwrap());
        assert!(names.settle(names.take(), &files).is_err());
        assert_eq!(names.lock().iter().collect::<Vec<_>>(), [&Place::At("out".parse().unwrap())]);
    }
}
