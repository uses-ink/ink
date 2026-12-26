//! What keeps a command of the host from writing while a server brings the folder to another layout.

use std::fs::{File, TryLockError};
use std::io::ErrorKind;
use std::os::unix::fs::OpenOptionsExt as _;

use exn::ResultExt;

use super::Layout;
use crate::error::Error;

impl Layout {
    /// Held by each command while it writes, and together by as many as there are. It waits for an upgrade to be done.
    pub(super) fn writing(&self) -> exn::Result<File, Error> {
        self.held(File::lock_shared)
    }

    /// Held by an upgrade, alone: it waits for the commands that write in the old layout, and says so, for one that is
    /// stopped holds it for as long as it is.
    pub(super) fn upgrading(&self) -> exn::Result<File, Error> {
        self.held(|file| match file.try_lock() {
            Err(TryLockError::WouldBlock) => {
                tracing::warn!("waiting for another ink-server command on this folder to end");
                file.lock()
            }
            taken => Ok(taken?),
        })
    }

    fn held(&self, lock: impl FnOnce(&File) -> std::io::Result<()>) -> exn::Result<File, Error> {
        let path = self.root.join("layout.lock");
        // One that is there is opened to read, which is all a lock needs: a folder that cannot be written is still listed.
        let opened = File::open(&path).or_else(|error| match error.kind() {
            ErrorKind::NotFound => File::options().create(true).append(true).mode(0o600).open(&path),
            _ => Err(error),
        });
        let locked = opened.and_then(|file| lock(&file).map(|()| file));
        locked.or_raise(|| Error::Keep { path })
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::time::Duration;

    use super::Layout;

    #[test]
    fn a_folder_that_cannot_be_written_is_still_looked_at() {
        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        drop(Layout::new(&root).settled().unwrap());
        let mode = |mode| std::fs::set_permissions(&root, PermissionsExt::from_mode(mode)).unwrap();
        std::fs::set_permissions(root.join("layout.lock"), PermissionsExt::from_mode(0o400)).unwrap();
        mode(0o500);
        let settled = Layout::new(&root).settled().map(drop);
        mode(0o700);
        settled.unwrap();
    }

    #[test]
    fn an_upgrade_waits_for_the_commands_that_write() {
        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let commands = [Layout::new(&root).settled().unwrap(), Layout::new(&root).settled().unwrap()];
        std::thread::scope(|scope| {
            let upgrade = scope.spawn(|| Layout::new(&root).upgrading().map(drop));
            // Long enough for it to have the lock, were it free.
            std::thread::sleep(Duration::from_millis(100));
            assert!(!upgrade.is_finished());
            drop(commands);
            upgrade.join().unwrap().unwrap();
        });
    }
}
