use std::fs::File;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;

use super::Dir;
use crate::error::Error;

impl Dir {
    /// A path as the filesystem resolves it, links followed; for a path not made yet, its parent resolved
    /// and its name kept.
    pub(crate) fn resolved(path: &Utf8Path) -> Utf8PathBuf {
        if let Ok(real) = path.canonicalize_utf8() {
            return real;
        }
        match (path.parent().filter(|p| !p.as_str().is_empty()), path.file_name()) {
            (Some(parent), Some(name)) => Self::resolved(parent).join(name),
            _ => std::path::absolute(path)
                .ok()
                .and_then(|p| Utf8PathBuf::from_path_buf(p).ok())
                .unwrap_or_else(|| path.to_owned()),
        }
    }

    /// The folder the output is in, locked until the handle is dropped, so two builds write one after the
    /// other. The lock is on the folder itself and leaves no file behind.
    pub(super) fn lock(root: &Utf8Path) -> exn::Result<File, Error> {
        let place = || Error::Place { path: root.to_string() };
        let parent = root.parent().ok_or_else(place)?;
        let failed = || Error::Write { path: parent.to_owned() };
        std::fs::create_dir_all(parent).or_raise(failed)?;
        let folder = File::open(parent).or_raise(failed)?;
        folder.lock().or_raise(failed)?;
        Ok(folder)
    }
}
