use std::fs::DirEntry;
use std::io::ErrorKind;
use std::marker::PhantomData;
use std::str::FromStr;
use std::time::SystemTime;

use camino::{Utf8Path, Utf8PathBuf};
use disk::whole;
use exn::{Exn, ResultExt};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::Error;
use crate::layout::Layout;

/// One fact the server keeps, in a file of its own as JSON. It is there whole or not at all, and only the server's
/// user may read it.
#[derive(Debug)]
pub struct Kept<T> {
    path: Utf8PathBuf,
    /// What an error names.
    shown: Utf8PathBuf,
    holds: PhantomData<T>,
}

impl<T> Kept<T> {
    /// The one at `path`, whether it is there or not.
    pub fn at(path: Utf8PathBuf) -> Self {
        Self { shown: path.clone(), path, holds: PhantomData }
    }

    /// The one in `folder` whose `name` is a secret, so an error names the folder alone.
    pub fn secret(folder: Utf8PathBuf, name: &str) -> Self {
        Self { path: folder.join(name), shown: folder, holds: PhantomData }
    }

    /// Where it is, as an error names it.
    pub fn shown(&self) -> &Utf8Path {
        &self.shown
    }

    fn failed(&self) -> Error {
        Error::Keep { path: self.shown.clone() }
    }

    /// Whether it is there.
    pub fn exists(&self) -> exn::Result<bool, Error> {
        self.path.try_exists().or_raise(|| self.failed())
    }

    /// When it was last written.
    pub fn written(&self) -> exn::Result<SystemTime, Error> {
        std::fs::metadata(&self.path).and_then(|file| file.modified()).or_raise(|| self.failed())
    }

    /// Deletes it; `false` when it was not there, so of several who try one alone has done it.
    pub fn delete(&self) -> exn::Result<bool, Error> {
        match std::fs::remove_file(&self.path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            gone => gone.and_then(|()| whole::settle(&self.path)).map(|()| true).or_raise(|| self.failed()),
        }
    }
}

impl<T: DeserializeOwned> Kept<T> {
    /// What it holds; `None` when it is not there.
    pub fn read(&self) -> exn::Result<Option<T>, Error> {
        self.parsed()?.transpose().or_raise(|| self.illegible())
    }

    /// Moves it to `aside` when it is there and holds something else; `false` when it does not.
    pub fn shelve(&self, aside: &Utf8Path) -> exn::Result<bool, Error> {
        if !matches!(self.parsed()?, Some(Err(_))) {
            return Ok(false);
        }
        std::fs::rename(&self.path, aside).and_then(|()| whole::settle(aside)).map(|()| true).or_raise(|| self.failed())
    }

    fn illegible(&self) -> Error {
        Error::Illegible { path: self.shown.clone() }
    }

    /// What is written there, read as a `T`.
    fn parsed(&self) -> exn::Result<Option<serde_json::Result<T>>, Error> {
        match std::fs::read(&self.path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            read => Ok(Some(serde_json::from_slice(&read.or_raise(|| self.illegible())?))),
        }
    }
}

impl<T: Serialize> Kept<T> {
    /// Writes it if it is not there yet; `false` when it is, and then it stays as it was.
    pub fn create(&self, value: &T) -> exn::Result<bool, Error> {
        let written = whole::written(&self.path, &self.text(value)?).or_raise(|| self.failed())?;
        match written.persist_noclobber(&self.path) {
            Ok(_) => whole::settle(&self.path).map(|()| true).or_raise(|| self.failed()),
            Err(error) if error.error.kind() == ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(error.error).or_raise(|| self.failed()),
        }
    }

    /// Writes it over the one that is there.
    pub fn replace(&self, value: &T) -> exn::Result<(), Error> {
        self.put(value)?;
        self.settle()
    }

    /// The same, but a power cut may undo it until it is [settled](Self::settle). When this fails, nothing was written.
    pub fn put(&self, value: &T) -> exn::Result<(), Error> {
        let written = whole::written(&self.path, &self.text(value)?).or_raise(|| self.failed())?;
        written.persist(&self.path).map(drop).map_err(|error| error.error).or_raise(|| self.failed())
    }

    /// Makes sure that what was put there outlasts a power cut.
    pub fn settle(&self) -> exn::Result<(), Error> {
        whole::settle(&self.path).or_raise(|| self.failed())
    }

    /// What it will hold, once there is a folder for it.
    fn text(&self, value: &T) -> exn::Result<Vec<u8>, Error> {
        if let Some(folder) = self.path.parent() {
            Layout::make(folder)?;
        }
        serde_json::to_vec(value).or_raise(|| self.failed())
    }
}

/// The names in a folder of such files that are a `T`: one being written has another kind of name.
pub fn names<T: FromStr + Ord>(folder: &Utf8Path) -> exn::Result<Vec<T>, Error> {
    let mut names: Vec<_> = entries(folder)?.iter().filter_map(|entry| name(entry)?.parse().ok()).collect();
    names.sort();
    Ok(names)
}

/// The names in a folder of folders that are a `T`. What has such a name and is no folder is bad, a link to one too, and
/// so is a folder with another name.
pub fn folders<T: FromStr + Ord>(folder: &Utf8Path) -> exn::Result<All<T>, Error> {
    let mut all = All::default();
    for entry in entries(folder)? {
        // A name that is no text is told of as near as text comes to it.
        let path = || folder.join(&*entry.file_name().to_string_lossy());
        let name = name(&entry).and_then(|name| name.parse().ok());
        let kind = entry.file_type().or_raise(|| Error::Illegible { path: path() });
        all.take(kind.and_then(|kind| match (name, kind.is_dir()) {
            (Some(name), true) => Ok(Some(name)),
            (None, false) => Ok(None),
            (Some(_), false) | (None, true) => Err(Error::Stray { path: path() }.into()),
        }));
    }
    all.there.sort();
    Ok(all)
}

fn name(entry: &DirEntry) -> Option<String> {
    entry.file_name().into_string().ok()
}

fn entries(folder: &Utf8Path) -> exn::Result<Vec<DirEntry>, Error> {
    match std::fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        all => all.and_then(Iterator::collect).or_raise(|| Error::Keep { path: folder.to_owned() }),
    }
}

/// All there is of one kind, as far as it can be read: one that cannot takes nothing from the others.
#[derive(Debug)]
pub struct All<T> {
    /// Those that can be read.
    pub there: Vec<T>,
    /// Why each of the others cannot.
    pub bad: Vec<Exn<Error>>,
}

impl<T> Default for All<T> {
    fn default() -> Self {
        Self { there: Vec::new(), bad: Vec::new() }
    }
}

impl<T> All<T> {
    /// Adds one, if there is one, or why it cannot be read; the same reason once.
    pub(crate) fn take(&mut self, one: exn::Result<Option<T>, Error>) {
        match one {
            Ok(one) => self.there.extend(one),
            Err(error) if self.bad.iter().any(|bad| **bad == *error) => {}
            Err(error) => self.bad.push(error),
        }
    }

    /// The same of what each leads to, with what was bad already.
    pub(crate) fn each<U>(self, of: impl Fn(T) -> exn::Result<Option<U>, Error>) -> All<U> {
        let mut all = All { there: Vec::new(), bad: self.bad };
        self.there.into_iter().for_each(|one| all.take(of(one)));
        all
    }

    /// Fails with the first that is bad.
    pub(crate) fn whole(self) -> exn::Result<Vec<T>, Error> {
        self.bad.into_iter().next().map_or(Ok(self.there), Err)
    }
}

#[cfg(test)]
mod tests {
    use super::Kept;

    #[test]
    fn an_error_does_not_say_a_secret_name() {
        let temp = tempfile::tempdir().unwrap();
        let folder = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        std::fs::write(folder.join("four-secret-words"), "not JSON").unwrap();
        let error = Kept::<u8>::secret(folder.clone(), "four-secret-words").read().unwrap_err();
        let said = format!("{error:?}");
        assert!(said.contains(folder.as_str()) && !said.contains("secret"), "{said}");
    }
}
