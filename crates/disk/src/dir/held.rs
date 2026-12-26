use std::collections::BTreeMap;
use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use camino::Utf8Path;
use exn::ResultExt;
use rayon::prelude::*;

use super::mark::Mark;
use crate::error::Error;

/// All there is in a folder that ink may replace: what the build that wrote it said of it, and each file as it is now.
#[derive(Default)]
pub(super) struct Held {
    pub mark: Mark,
    /// By the path from the folder. They are asked how they are once, here.
    pub files: BTreeMap<String, Metadata>,
}

impl Held {
    /// What `path` holds, or the first file that no build of ink's put there. The only folders ink may replace are those
    /// that are absent or empty, or an earlier build and nothing more. The mark lists every file of its build, so a file
    /// someone added since is seen.
    pub(super) fn at(path: &Utf8Path) -> exn::Result<Result<Self, String>, Error> {
        let read = || Error::Read { path: path.to_owned() };
        if !path.try_exists().or_raise(read)? {
            return Ok(Ok(Self::default()));
        }
        let Some(mark) = Self::mark(path)? else {
            return Ok(Err(Mark::NAME.to_owned()));
        };
        let ours = mark.wrote();
        let (mut files, mut others) = (BTreeMap::new(), Vec::new());
        for (file, meta) in Self::look(path.as_std_path()).or_raise(read)? {
            let name = Self::name(path, &file);
            // One whose name is no text is nobody's build's.
            if file.to_str().is_some() && ours(&name) {
                files.insert(name, meta);
            } else {
                others.push(name);
            }
        }
        Ok(others.into_iter().min().map_or(Ok(Self { mark, files }), Err))
    }

    /// Every file under a folder. Folders are looked at by all who are free, since most hold one page each.
    fn look(folder: &Path) -> std::io::Result<Vec<(PathBuf, Metadata)>> {
        let (mut files, mut folders) = (Vec::new(), Vec::new());
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                folders.push(entry.path());
            } else {
                files.push((entry.path(), entry.metadata()?));
            }
        }
        let inside = folders.par_iter().map(|folder| Self::look(folder)).collect::<std::io::Result<Vec<_>>>()?;
        files.extend(inside.into_iter().flatten());
        Ok(files)
    }

    /// The path of a file from the folder it was found in, as a mark has it: with `/` on every system, and composed on a
    /// mac, which may keep a letter and its accent apart and takes both for one name.
    fn name(from: &Utf8Path, file: &Path) -> String {
        let inside = file.strip_prefix(from).unwrap_or(file);
        let parts: Vec<_> = inside.components().map(|part| part.as_os_str().to_string_lossy()).collect();
        let name = parts.join("/");
        match name.parse::<model::Path>() {
            Ok(composed) if cfg!(target_os = "macos") => composed.to_string(),
            _ => name,
        }
    }

    /// The mark of a folder, an empty one when it has none. `None` when a file of that name is no mark: it is
    /// somebody's, so all of the folder is.
    fn mark(path: &Utf8Path) -> exn::Result<Option<Mark>, Error> {
        let read = || Error::Read { path: path.to_owned() };
        match std::fs::File::open(path.join(Mark::NAME)) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Some(Mark::default())),
            file => Mark::read(file.or_raise(read)?).or_raise(read),
        }
    }

    /// Deletes a folder, if there is one and all in it is ink's: its mark last, so that stopped halfway what is left is
    /// still known for ink's. With a file of somebody's in it, nothing is deleted.
    pub(super) fn clear(path: &Utf8Path) -> exn::Result<(), Error> {
        let read = || Error::Read { path: path.to_owned() };
        let write = || Error::Write { path: path.to_owned() };
        if !path.try_exists().or_raise(read)? {
            return Ok(());
        }
        let foreign = |file: String| Error::Foreign { path: path.to_owned(), file };
        // All of it is looked at before the first file goes.
        let held = Self::at(path)?.map_err(foreign)?;
        if let Some(file) = Self::empty(path, path.as_std_path(), &held.mark.wrote()).or_raise(write)? {
            exn::bail!(foreign(file));
        }
        match std::fs::remove_file(path.join(Mark::NAME)) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            removed => removed.or_raise(write)?,
        }
        std::fs::remove_dir(path).or_raise(write)
    }

    /// Deletes all in a folder under `root` that is `ours`, but the mark, and gives the first file that is not.
    fn empty(root: &Utf8Path, folder: &Path, ours: &(impl Fn(&str) -> bool + Sync)) -> std::io::Result<Option<String>> {
        let (mut folders, mut others) = (Vec::new(), Vec::new());
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            let name = Self::name(root, &path);
            if entry.file_type()?.is_dir() {
                folders.push(path);
            } else if path.to_str().is_none() || !ours(&name) {
                others.push(name);
            } else if name != Mark::NAME {
                std::fs::remove_file(path)?;
            }
        }
        let inside = folders.par_iter().map(|folder| {
            let other = Self::empty(root, folder, ours)?;
            if other.is_none() {
                std::fs::remove_dir(folder)?;
            }
            Ok(other)
        });
        others.extend(inside.collect::<std::io::Result<Vec<_>>>()?.into_iter().flatten());
        Ok(others.into_iter().min())
    }
}
