use std::fs::{File, create_dir_all};
use std::io::Write as _;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;
use model::Path;

use crate::error::Error;

/// A folder that holds nothing yet, filled without writing over anything.
#[derive(Debug, Clone)]
pub struct Fresh(Utf8PathBuf);

impl Fresh {
    /// One at a path.
    #[must_use]
    pub fn new(root: impl Into<Utf8PathBuf>) -> Self {
        Self(root.into())
    }

    /// Whether it can be filled: nothing is there, or a folder with nothing but hidden files, which ink reads none of.
    ///
    /// # Errors
    /// What is there, or that it cannot be looked at.
    pub fn check(&self) -> exn::Result<(), Error> {
        let path = || self.0.clone();
        let hidden = |entry: std::io::Result<std::fs::DirEntry>| {
            entry.is_ok_and(|entry| entry.file_name().as_encoded_bytes().starts_with(b"."))
        };
        match std::fs::read_dir(&self.0).map(|mut entries| entries.all(hidden)) {
            Ok(true) => Ok(()),
            Ok(false) => exn::bail!(Error::Taken { path: path() }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => exn::bail!(Error::File { path: path() }),
            Err(error) => Err(exn::Exn::new(error).raise(Error::Read { path: path() })),
        }
    }

    /// Puts these files in it. A new folder gets all or none of them in one step. One that is there stays the folder
    /// it is, so that a shell in it sees them, and gets them one by one.
    ///
    /// # Errors
    /// When something is there already, or it cannot be written.
    pub fn fill<'a>(&self, files: impl IntoIterator<Item = (&'a Path, &'a [u8])>) -> exn::Result<(), Error> {
        self.check()?;
        let failed = || Error::Write { path: self.0.clone() };
        let above = self.0.parent().filter(|above| !above.as_str().is_empty()).unwrap_or(Utf8Path::new("."));
        // In a folder that is there the work is done inside it: it may be a mount of its own, and the one above it may
        // not be the writer's. The dot hides it meanwhile.
        let stands = self.0.is_dir();
        let by = if stands { self.0.as_path() } else { above };
        create_dir_all(by).or_raise(failed)?;
        let next = tempfile::TempDir::with_prefix_in(".ink-", by).or_raise(failed)?;
        // Inside the one for this process alone, so that the folder has the rights a new one of theirs has.
        let inside = next.path().join("folder");
        create_dir_all(&inside).or_raise(failed)?;
        for (path, bytes) in files {
            let failed = || Error::Write { path: self.0.join(path.as_str()) };
            let file = inside.join(path.as_str());
            if let Some(folder) = file.parent() {
                create_dir_all(folder).or_raise(failed)?;
            }
            File::create_new(&file).and_then(|mut file| file.write_all(bytes)).or_raise(failed)?;
        }
        if !stands {
            return std::fs::rename(&inside, &self.0).or_raise(failed);
        }
        for entry in std::fs::read_dir(&inside).or_raise(failed)? {
            let entry = entry.or_raise(failed)?;
            std::fs::rename(entry.path(), self.0.as_std_path().join(entry.file_name())).or_raise(failed)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Fresh;
    use crate::error::Error;

    #[test]
    fn a_folder_is_filled_whole_and_never_over_another() {
        let place = tempfile::tempdir().unwrap();
        let root = camino::Utf8Path::from_path(place.path()).unwrap();
        let (file, clash): (model::Path, model::Path) = ("a/b.md".parse().unwrap(), "a".parse().unwrap());
        let fresh = Fresh::new(root.join("new/blog"));
        let both: [(_, &[u8]); 2] = [(&file, b"hi"), (&clash, b"a file where a folder is")];
        assert!(matches!(fresh.fill(both).map_err(|e| (*e).clone()), Err(Error::Write { .. })));
        assert_eq!(std::fs::read_dir(root.join("new")).unwrap().count(), 0, "nothing is left of one that failed");
        fresh.fill([(&file, &b"hi"[..])]).unwrap();
        assert_eq!(std::fs::read(root.join("new/blog/a/b.md")).unwrap(), b"hi");
        assert!(matches!(fresh.fill([]).map_err(|e| (*e).clone()), Err(Error::Taken { .. })));
        std::fs::create_dir_all(root.join("mine/.git")).unwrap();
        Fresh::new(root.join("mine")).fill([(&file, &b"hi"[..])]).unwrap();
        assert!(root.join("mine/a/b.md").is_file() && root.join("mine/.git").is_dir());
        let onto = Fresh::new(root.join("new/blog/a/b.md"));
        assert!(matches!(onto.check().map_err(|e| (*e).clone()), Err(Error::File { .. })));
    }
    /// The folder stays the one it was, whatever may not be written beside it.
    // Only unix numbers a folder and shuts it by its mode.
    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_there_is_filled_where_it_is() {
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
        let place = tempfile::tempdir().unwrap();
        let root = camino::Utf8Path::from_path(place.path()).unwrap();
        let file: model::Path = "a/b.md".parse().unwrap();
        std::fs::create_dir_all(root.join("mine/.git")).unwrap();
        let before = std::fs::metadata(root.join("mine")).unwrap().ino();
        Fresh::new(root.join("mine")).fill([(&file, &b"hi"[..])]).unwrap();
        assert_eq!(std::fs::metadata(root.join("mine")).unwrap().ino(), before);
        // A folder of the writer's own, under one they may not write in.
        std::fs::create_dir_all(root.join("theirs/mine")).unwrap();
        let may = |mode| {
            let rights = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(root.join("theirs"), rights).unwrap();
        };
        may(0o555);
        let filled = Fresh::new(root.join("theirs/mine")).fill([(&file, &b"hi"[..])]);
        may(0o755);
        filled.unwrap();
        assert_eq!(std::fs::read_dir(root.join("theirs/mine")).unwrap().count(), 1, "nothing else is left in it");
    }
}
