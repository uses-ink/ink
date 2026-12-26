mod packs;
#[cfg(test)]
mod tests;

use std::io::ErrorKind;

use camino::{Utf8Path, Utf8PathBuf};
use disk::{Still, whole};
use exn::ResultExt;
use gix_hash::ObjectId;
use gix_lock::acquire::Fail;
use gix_ref::store::WriteReflog;
use gix_ref::transaction::{Change, LogChange, PreviousValue, RefEdit, RefLog};
use gix_ref::{FullName, Target};

use crate::HASH;
use crate::error::{Error, Result};

/// The branch a site is made from.
pub const MAIN: &str = "refs/heads/main";
const HEAD: &str = "HEAD";
/// The commit the folder was last made to hold, whether it could be built or not.
pub const FOLDER: &str = "refs/ink/folder";

/// What a writer pushed so far: a bare repository like any other, which `git` can read too.
///
/// One `Repo` at a time may be open on a folder. A pack that comes in lies apart until it is settled, so what is
/// here is always whole.
#[derive(Debug)]
pub struct Repo {
    at: Utf8PathBuf,
    incoming: Utf8PathBuf,
}

impl Repo {
    /// The repository at `at`, made when missing. A pack comes into `incoming`, which may be on another disk; what an
    /// earlier push left there is deleted.
    ///
    /// # Errors
    /// When it cannot be made or written.
    pub fn open(at: &Utf8Path, incoming: &Utf8Path) -> Result<Self> {
        let repo = Self { at: at.to_owned(), incoming: incoming.to_owned() };
        let made = || {
            for folder in [&repo.packs(), &at.join("refs/heads")] {
                std::fs::create_dir_all(folder)?;
            }
            whole::sweep(&repo.packs())?;
            Self::emptied(&repo.incoming)?;
            std::fs::create_dir_all(repo.incoming.join("pack"))?;
            // The names of the folders too: a ref in one that is not on the disk is not.
            [repo.packs(), at.join("refs/heads")].iter().try_for_each(|folder| repo.named(folder))
        };
        made().or_raise(|| Error::Repo)?;
        // Only a server that was stopped halfway leaves one, and nothing would move a ref past it again.
        for name in [HEAD, MAIN, FOLDER, "packed-refs"] {
            Self::absent(std::fs::remove_file(at.join(name).with_added_extension("lock"))).or_raise(|| Error::Repo)?;
        }
        // Where a clone of it would start.
        repo.edit(HEAD, Self::to(Target::Symbolic(Self::name(MAIN)?)))?;
        Ok(repo)
    }

    /// Where its objects are.
    #[must_use]
    pub fn objects(&self) -> Utf8PathBuf {
        self.at.join("objects")
    }

    /// Where a pack is put until it is settled.
    #[must_use]
    pub fn incoming(&self) -> &Utf8Path {
        &self.incoming
    }

    /// Where a ref points.
    pub(crate) fn tip(&self, name: &str) -> Result<Option<ObjectId>> {
        let found = self.refs().try_find(name).map_err(broken)?;
        Ok(found.and_then(|found| found.target.try_into_id().ok()))
    }

    /// Moves `main`, which needs every pack here from then on.
    pub(crate) fn publish(&self, tip: ObjectId, still: &Still<'_>) -> Result<()> {
        let kept = || {
            let fresh = self.fresh()?;
            fresh.iter().try_for_each(|pack| std::fs::remove_file(pack.with_extension(Self::FRESH)))
        };
        kept().or_raise(|| Error::Repo)?;
        self.point(MAIN, Some(tip), still)
    }

    /// Points a ref somewhere, or nowhere, for one who may do so `still`.
    pub(crate) fn point(&self, name: &str, to: Option<ObjectId>, _still: &Still<'_>) -> Result<()> {
        let nowhere = Change::Delete { expected: PreviousValue::Any, log: RefLog::AndReference };
        self.edit(name, to.map_or(nowhere, |id| Self::to(Target::Object(id))))
    }

    fn to(new: Target) -> Change {
        Change::Update { log: LogChange::default(), expected: PreviousValue::Any, new }
    }

    fn name(name: &str) -> Result<FullName> {
        FullName::try_from(name).map_err(broken)
    }

    fn edit(&self, name: &str, change: Change) -> Result<()> {
        let edit = RefEdit { change, name: Self::name(name)?, deref: false };
        let refs = self.refs();
        let ready = refs.transaction().prepare([edit], Fail::Immediately, Fail::Immediately);
        ready.and_then(|ready| ready.commit(None)).map_err(broken)?;
        self.lasting(name).or_raise(|| Error::Repo)
    }

    /// Waits until a ref is safe on the disk, or the lack of it: gitoxide does not.
    fn lasting(&self, name: &str) -> std::io::Result<()> {
        let path = self.at.join(name);
        match std::fs::File::open(&path) {
            Ok(file) => file.sync_all()?,
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        self.named(&path)
    }

    /// Waits until the name of `path` and of each folder it is in, down to the repository's own, is safe on the disk.
    /// One may be gone: gitoxide deletes a folder with the last ref in it.
    fn named(&self, path: &Utf8Path) -> std::io::Result<()> {
        let inside = path.ancestors().take_while(|path| path.starts_with(&self.at));
        for path in inside {
            match whole::settle(path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// Forgets all that was pushed. What the folder holds stays, and is no longer known to come from here.
    pub(crate) fn forget(&self, still: &Still<'_>) -> Result<()> {
        self.point(MAIN, None, still)?;
        self.point(FOLDER, None, still)?;
        Self::emptied(&self.objects()).or_raise(|| Error::Repo)?;
        std::fs::create_dir_all(self.packs()).or_raise(|| Error::Repo)
    }

    /// Made anew each time: a store stays on the thread it was made on.
    fn refs(&self) -> gix_ref::file::Store {
        let mut refs = gix_ref::file::Store::at(self.at.as_std_path().to_owned(), HASH);
        // It would ask who moved a ref, which here is always the writer.
        refs.write_reflog = WriteReflog::Disable;
        refs
    }

    fn packs(&self) -> Utf8PathBuf {
        self.objects().join("pack")
    }

    fn emptied(folder: &Utf8Path) -> std::io::Result<()> {
        Self::absent(std::fs::remove_dir_all(folder))
    }

    /// What was to be deleted is not there, whoever did it.
    fn absent(gone: std::io::Result<()>) -> std::io::Result<()> {
        match gone {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// An error of gitoxide as a cause of ours.
pub fn broken(error: impl std::error::Error + Send + Sync + 'static) -> exn::Exn<Error> {
    exn::Exn::new(error).raise(Error::Repo)
}
