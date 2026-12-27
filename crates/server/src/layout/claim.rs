use std::fs::{File, TryLockError};
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt as _;

use camino::Utf8Path;
use disk::whole;
use exn::ResultExt;
use procfs::{Lock, LockKind, LockType};

use super::Layout;
use crate::error::Error;
use crate::kept::All;
use crate::writers::Writers;

/// The right to run on a [`Layout`], held by one server at a time and given back when dropped.
#[derive(Debug)]
pub struct Claim {
    lock: File,
    layout: Layout,
}

/// Closing the folder is not enough: a program that is being started holds a copy of it, and so the lock, for a moment.
impl Drop for Claim {
    fn drop(&mut self) {
        if let Err(error) = self.lock.unlock() {
            tracing::warn!(root = %self.layout.root, %error, "the folder is let go only once it is closed");
        }
    }
}

impl Layout {
    /// Takes the right to run on the folder, and changes nothing that is in it: [`Claim::bring`] does.
    ///
    /// # Errors
    /// When it cannot be made, another server runs on it, or this ink-server does not start on its layout.
    pub fn claim(&self) -> exn::Result<Claim, Error> {
        Self::make(&self.root)?;
        let failed = || Error::Keep { path: self.root.clone() };
        let folder = File::open(&self.root).or_raise(failed)?;
        match folder.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => exn::bail!(Error::Busy { path: self.root.clone() }),
            Err(TryLockError::Error(error)) => return Err(error).or_raise(failed),
        }
        let claim = Claim { lock: folder, layout: self.clone() };
        self.startable()?;
        Ok(claim)
    }
}

impl Claim {
    /// Brings the folder to this ink-server's layout, and makes the folders that must be there, for this user alone.
    /// No older ink-server starts on it afterwards, so whatever else may keep a start from working comes first.
    ///
    /// # Errors
    /// When an upgrade fails, or the folders cannot be made or used.
    pub fn bring(&self) -> exn::Result<(), Error> {
        let layout = &self.layout;
        layout.upgrade()?;
        layout.peopled()?;
        let (writers, builds) = (layout.writers(), layout.builds());
        for path in [layout.keys(), layout.labels(), writers, layout.dues(), layout.aheads(), builds] {
            Layout::make(&path)?;
        }
        layout.joined()
    }
}

impl Layout {
    /// Whether a server runs on them, found out without taking the right from one that is starting: it holds an flock
    /// for writing. The lock is matched by inode alone, for btrfs lists another device there than stat does.
    ///
    /// # Errors
    /// When the folder or the list of locks cannot be read.
    pub fn served(&self) -> exn::Result<bool, Error> {
        let failed = || Error::Keep { path: self.root.clone() };
        let folder = std::fs::metadata(&self.root).or_raise(failed)?;
        let locks = procfs::locks().or_raise(failed)?;
        let claimed = |lock: &Lock| matches!((&lock.lock_type, &lock.kind), (LockType::FLock, LockKind::Write));
        Ok(locks.iter().any(|lock| lock.inode == folder.ino() && claimed(lock)))
    }
}

impl Layout {
    /// Makes sure that somebody is there where something is: a server that skips all of it would start as if nobody ever came.
    ///
    /// # Errors
    /// When nobody is, or that cannot be read.
    pub fn peopled(&self) -> exn::Result<(), Error> {
        let (writers, All { there, bad }) = (Writers::new(self.clone()), self.everyone()?);
        let mut why = bad.into_iter().next();
        for handle in there {
            match writers.find(&handle) {
                Ok(Some(_)) => return Ok(()),
                // The folder of one who got no further than wanting the name.
                Ok(None) => {}
                Err(error) => drop(why.get_or_insert(error)),
            }
        }
        if let Some(why) = why {
            return Err(why.raise(Error::Illegible { path: self.writers() }));
        }
        Ok(())
    }

    /// Makes sure that a file in `scratch` can have a second name among the writers: `undo` keeps their files by such names
    /// and swaps two folders, and neither is done between two file systems.
    fn joined(&self) -> exn::Result<(), Error> {
        let (from, to) = (self.scratch(), self.writers());
        let failed = |path: &Utf8Path| Error::Keep { path: path.to_owned() };
        let one = whole::written(&from.join("link"), b"").or_raise(|| failed(&from))?;
        // No handle has a dot, so nobody takes it for a writer.
        let other =
            tempfile::Builder::new().prefix(whole::HALF).make_in(&to, |path| std::fs::hard_link(one.path(), path));
        match other {
            Err(error) if matches!(error.kind(), ErrorKind::CrossesDevices | ErrorKind::Unsupported) => {
                Err(error).or_raise(|| Error::Apart { path: from })
            }
            other => other.map(drop).or_raise(|| failed(&to)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, Layout};

    #[test]
    fn one_server_at_a_time_runs_on_a_folder() {
        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
        let claim = Layout::new(&root).claim().unwrap();
        assert!(Layout::new(&root).served().unwrap());
        let refused = Layout::new(&root).claim().unwrap_err();
        assert_eq!(*refused, Error::Busy { path: root.clone() });
        drop(claim);
        assert!(!Layout::new(&root).served().unwrap());
        assert!(Layout::new(&root).claim().is_ok());
    }

    #[test]
    fn a_folder_is_let_go_although_a_program_that_starts_holds_a_copy_of_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
        let claim = Layout::new(&root).claim().unwrap();
        let _copy = claim.lock.try_clone().unwrap();
        drop(claim);
        assert!(Layout::new(&root).claim().is_ok());
    }

    #[test]
    fn a_lock_that_is_no_claim_is_no_server() {
        use std::os::unix::fs::MetadataExt as _;

        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let folder = std::fs::File::open(&root).unwrap();
        folder.lock_shared().unwrap();
        assert!(!Layout::new(&root).served().unwrap());
        folder.unlock().unwrap();
        // One of the other kind, which `fcntl` takes.
        rustix::fs::fcntl_lock(&folder, rustix::fs::FlockOperation::NonBlockingLockShared).unwrap();
        assert!(procfs::locks().unwrap().iter().any(|lock| lock.inode == folder.metadata().unwrap().ino()));
        assert!(!Layout::new(&root).served().unwrap());
    }

    #[test]
    fn nothing_is_left_of_the_look_whether_scratch_is_on_the_same_disk() {
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
        layout.claim().unwrap().bring().unwrap();
        for folder in [layout.writers(), layout.scratch(), layout.builds()] {
            let files = std::fs::read_dir(folder).unwrap().filter(|entry| entry.as_ref().unwrap().path().is_file());
            assert_eq!(files.count(), 0);
        }
    }
}
