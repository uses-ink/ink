use std::fs::File;
#[cfg(unix)]
use std::fs::TryLockError;
#[cfg(unix)]
use std::io::ErrorKind;
use std::io::{Result, Write as _};

use camino::Utf8Path;
use exn::{IteratorExt as _, ResultExt};
use tempfile::NamedTempFile;

use crate::error::Error;

/// What the name of a file begins with until it is whole. One that is there still was left by a stop.
pub const HALF: &str = ".half-";

/// Deletes what stops left in a folder of files that were never whole, and of folders that were to be deleted. A file
/// that somebody writes now, in this program or another, is locked and stays. Only a server sweeps: windows opens no
/// folder to lock it.
///
/// # Errors
/// When the folder cannot be read, or one cannot be deleted; the others are deleted all the same.
#[cfg(unix)]
pub fn sweep(folder: &Utf8Path) -> Result<()> {
    let entries = match folder.read_dir_utf8() {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    let mut swept = Ok(());
    for entry in entries {
        let entry = match entry {
            // Its name is no text, so it is not of these.
            Err(error) if error.kind() == ErrorKind::InvalidData => continue,
            entry => entry?,
        };
        if !half(entry.file_name()) {
            continue;
        }
        let folder = entry.file_type()?.is_dir();
        let gone = match File::open(entry.path()) {
            // A build may shut its folders, and whoever locks one has it open.
            Err(error) if folder && error.kind() == ErrorKind::PermissionDenied => crate::raze(entry.path()),
            Err(error) => Err(error),
            Ok(file) => match file.try_lock() {
                Ok(()) if folder => crate::raze(entry.path()),
                Ok(()) => std::fs::remove_file(entry.path()),
                Err(TryLockError::WouldBlock) => Ok(()),
                Err(TryLockError::Error(error)) => Err(error),
            },
        };
        // Whole by now, under its own name.
        let gone = gone.or_else(|error| if error.kind() == ErrorKind::NotFound { Ok(()) } else { Err(error) });
        swept = swept.and(gone);
    }
    swept
}

/// Whether a file of this name was never whole.
#[must_use]
pub fn half(name: &str) -> bool {
    name.starts_with(HALF)
}

/// Puts `text` at `path` in place of what is there, whole or not at all, and waits until it is safe on the disk.
///
/// # Errors
/// When it cannot be written; what was there is still there then.
pub fn replace(path: &Utf8Path, text: &[u8]) -> Result<()> {
    written(path, text)?.persist(path)?;
    settle(path)
}

/// A file that holds `text`, safe on the disk, to be put at `path`.
///
/// # Errors
/// When it cannot be written.
pub fn written(path: &Utf8Path, text: &[u8]) -> Result<NamedTempFile> {
    let mut file = tempfile::Builder::new().prefix(HALF).tempfile_in(folder(path))?;
    // Until it is dropped, which is after it got its name.
    file.as_file().lock()?;
    file.write_all(text)?;
    file.as_file().sync_all()?;
    Ok(file)
}

/// Makes sure that what became of the name at `path` outlasts a power cut: a key taken off must not come back.
///
/// # Errors
/// When the folder it is in cannot be read.
pub fn settle(path: &Utf8Path) -> Result<()> {
    // Windows lets no program flush a folder.
    if cfg!(windows) {
        return Ok(());
    }
    File::open(folder(path))?.sync_all()
}

/// Puts `next` at `root` in one step; what was there, if anything, is then at `next`. Where the file
/// system cannot swap two folders, it goes through `old`, and is put back if the second step fails.
pub(crate) fn swap(root: &Utf8Path, next: &Utf8Path, old: &Utf8Path) -> exn::Result<(), Error> {
    let failed = || Error::Write { path: root.to_owned() };
    if !root.exists() {
        return std::fs::rename(next, root).or_raise(failed);
    }
    #[cfg(any(target_os = "linux", target_vendor = "apple"))]
    if exchanged(next, root).or_raise(failed)? {
        return Ok(());
    }
    std::fs::rename(root, old).or_raise(failed)?;
    if let Err(error) = std::fs::rename(next, root) {
        let stuck = std::fs::rename(old, root).err();
        return Err([error].into_iter().chain(stuck).raise(failed()));
    }
    // They have changed places by now: only what was there is not where it is looked for yet.
    if let Err(error) = std::fs::rename(old, next) {
        tracing::error!(%error, "what was at {root} before is left at {old}");
    }
    Ok(())
}

/// Swaps two folders in one step, where the system and the file system can.
#[cfg(any(target_os = "linux", target_vendor = "apple"))]
fn exchanged(next: &Utf8Path, root: &Utf8Path) -> Result<bool> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    use rustix::io::Errno;

    // The last two are one number on linux and two on a mac.
    let cannot = [Errno::INVAL, Errno::NOSYS, Errno::OPNOTSUPP, Errno::NOTSUP];
    match renameat_with(CWD, next.as_std_path(), CWD, root.as_std_path(), RenameFlags::EXCHANGE) {
        Ok(()) => Ok(true),
        Err(error) if cannot.contains(&error) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// The folder a path is in.
pub(crate) fn folder(path: &Utf8Path) -> &Utf8Path {
    path.parent().filter(|folder| !folder.as_str().is_empty()).unwrap_or(Utf8Path::new("."))
}

#[cfg(all(test, unix))]
mod tests {
    use camino::Utf8PathBuf;

    use super::{sweep, written};

    #[test]
    fn what_a_stop_left_is_swept_and_what_is_being_written_is_not() {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        for name in [".half-left", "about"] {
            std::fs::write(root.join(name), "text").unwrap();
        }
        std::fs::create_dir_all(root.join(".half-folder/in")).unwrap();
        std::fs::write(root.join(".half-folder/in/a"), "text").unwrap();
        // A build may shut its folders.
        for shut in [".half-folder/in", ".half-folder"] {
            std::fs::set_permissions(root.join(shut), std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
        }
        let half = written(&root.join("reads"), b"text").unwrap();
        sweep(&root).unwrap();
        assert!(![".half-left", ".half-folder"].iter().any(|name| root.join(name).exists()));
        assert!(root.join("about").exists() && half.path().exists());
        half.persist(root.join("reads")).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("reads")).unwrap(), "text");
        sweep(&root.join("gone")).unwrap();
    }
}
