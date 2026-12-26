//! What there is of one writer, and where.

use std::io::ErrorKind;

use camino::Utf8PathBuf;
use disk::Places;
use exn::ResultExt;
use model::Handle;
use strum::VariantArray as _;

use super::Layout;
use crate::error::Error;
use crate::kept::{self, All};

/// What is kept of one writer, in a folder of their own. A backup reads it while they leave, in the order of the names: what
/// is known of them comes last of all, so one that misses a thing of theirs says that they left, and a start on it ends that.
#[derive(Debug, Clone, Copy, strum::AsRefStr, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum Own {
    /// How often their pages are read.
    Reads,
    /// The same from before, when it could not be read and counting began anew.
    Unread,
    /// What is kept of their domains.
    Domain,
    /// What they sent.
    Folder,
    /// That, for the moment in which it changes places, where the system cannot swap two folders.
    Aside,
    /// What they pushed with git.
    Repo,
    /// What is known of them, which alone outlasts them: it keeps their name from anyone else.
    Who,
}

impl Own {
    /// Whether it is a folder, and not one file.
    const fn folder(self) -> bool {
        match self {
            Self::Folder | Self::Aside | Self::Repo => true,
            Self::Reads | Self::Unread | Self::Domain | Self::Who => false,
        }
    }

    /// Whether it outlasts a writer who left. What is new here says it too, and until it does nothing compiles.
    pub(super) const fn stays(self) -> bool {
        match self {
            Self::Who => true,
            Self::Reads | Self::Unread | Self::Domain | Self::Folder | Self::Aside | Self::Repo => false,
        }
    }
}

/// What the server makes for one writer, and can make again.
#[derive(Debug, Clone, Copy, strum::AsRefStr)]
#[strum(serialize_all = "lowercase")]
enum Work {
    Uploads,
    Undo,
}

/// What the programs that read a writer's files write, in the [folder](Layout::builds) for that.
#[derive(Debug, Clone, Copy, strum::AsRefStr)]
#[strum(serialize_all = "lowercase")]
enum Built {
    Site,
    Cache,
    Incoming,
}

impl Layout {
    /// Everyone there ever was, by handle: only a folder is a writer, and one with [no link](Self::direct) in it.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub(crate) fn everyone(&self) -> exn::Result<All<Handle>, Error> {
        Ok(kept::folders(&self.writers())?.each(|handle: Handle| self.direct(&handle).map(|()| Some(handle))))
    }

    /// Makes sure that what a writer sent is in their own folder: a link would lead the server, and all they send, to
    /// anywhere on the machine.
    ///
    /// # Errors
    /// When something else is where a folder is to be, or that cannot be read.
    pub(crate) fn direct(&self, handle: &Handle) -> exn::Result<(), Error> {
        let folders = Own::VARIANTS.iter().filter(|what| what.folder()).map(|what| self.own(handle, *what));
        for path in std::iter::once(self.writer(handle)).chain(folders) {
            match path.symlink_metadata() {
                Ok(there) if there.is_dir() => {}
                Ok(_) => exn::bail!(Error::Stray { path }),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error).or_raise(|| Error::Illegible { path: self.writer(handle) }),
            }
        }
        Ok(())
    }

    /// All that is a writer's.
    #[must_use]
    pub fn writer(&self, handle: &Handle) -> Utf8PathBuf {
        self.writers().join(handle.as_str())
    }

    /// What is known of one writer.
    #[must_use]
    pub fn who(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Who)
    }

    /// How often a writer's pages are read.
    #[must_use]
    pub fn reads(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Reads)
    }

    /// Where that is moved when it cannot be read.
    #[must_use]
    pub fn unread(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Unread)
    }

    /// What is kept of one writer's domains.
    #[must_use]
    pub fn book(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Domain)
    }

    /// What a writer sent.
    #[must_use]
    pub fn folder(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Folder)
    }

    /// What a writer pushed with git.
    #[must_use]
    pub fn repo(&self, handle: &Handle) -> Utf8PathBuf {
        self.own(handle, Own::Repo)
    }

    /// All that the server makes for a writer.
    #[must_use]
    pub fn made(&self, handle: &Handle) -> Utf8PathBuf {
        self.scratch().join("writers").join(handle.as_str())
    }

    /// All that builds of a writer's folder and their pushes wrote.
    #[must_use]
    pub fn built(&self, handle: &Handle) -> Utf8PathBuf {
        self.builds().join(handle.as_str())
    }

    /// A writer's site, and what its last build held: a folder of its own, all of which that writer's builds may change.
    #[must_use]
    pub fn site(&self, handle: &Handle) -> Utf8PathBuf {
        self.output(handle, Built::Site)
    }

    /// A writer's pictures.
    #[must_use]
    pub fn cache(&self, handle: &Handle) -> Utf8PathBuf {
        self.output(handle, Built::Cache)
    }

    /// Where a pack that a writer pushes is put until it is read.
    #[must_use]
    pub fn incoming(&self, handle: &Handle) -> Utf8PathBuf {
        self.output(handle, Built::Incoming)
    }

    /// A writer's folder and what goes with it.
    #[must_use]
    pub fn places(&self, handle: &Handle) -> Places {
        Places {
            files: self.folder(handle),
            aside: self.own(handle, Own::Aside),
            drafts: self.work(handle, Work::Uploads),
            before: self.work(handle, Work::Undo),
            due: self.due(handle),
            lock: self.lock,
        }
    }

    /// Whether a writer ever sent anything that is there still.
    pub(crate) fn sent(&self, handle: &Handle) -> bool {
        [Own::Folder, Own::Aside].into_iter().any(|what| self.own(handle, what).exists())
    }

    /// Whether anything a writer sent or pushed is there.
    pub(crate) fn owns(&self, handle: &Handle) -> bool {
        Own::VARIANTS.iter().any(|what| what.folder() && self.own(handle, *what).exists())
    }

    pub(super) fn own(&self, handle: &Handle, what: Own) -> Utf8PathBuf {
        self.writer(handle).join(what.as_ref())
    }

    fn work(&self, handle: &Handle, what: Work) -> Utf8PathBuf {
        self.made(handle).join(what.as_ref())
    }

    fn output(&self, handle: &Handle, what: Built) -> Utf8PathBuf {
        self.built(handle).join(what.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray as _;

    use super::Own;

    #[test]
    fn what_is_known_of_a_writer_comes_after_all_that_goes_with_them() {
        for what in Own::VARIANTS {
            assert!(what.stays() == (what.as_ref() == "who") && what.as_ref() <= "who", "{what:?}");
        }
    }
}
