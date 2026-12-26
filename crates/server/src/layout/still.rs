//! What keeps a command of the host from writing while a server brings the folder to another layout.

use std::fs::File;
use std::io::ErrorKind;
use std::os::unix::fs::OpenOptionsExt as _;
use std::time::Duration;

use disk::{Hold, Lock, Unheld};
use exn::{ErrorExt as _, ResultExt};

use super::Layout;
use crate::error::Error;

impl Layout {
    /// Held by each command while it writes, and together by as many as there are. It waits for an upgrade, for as long
    /// as any lock of these folders is waited for.
    pub(super) fn writing(&self) -> exn::Result<Hold, Error> {
        self.held(Lock::beside)
    }

    /// Held by an upgrade, alone: it waits likewise for the commands that write in the old layout, and says that it
    /// does.
    pub(super) fn upgrading(&self) -> exn::Result<Hold, Error> {
        self.held(|lock, file| {
            let again = file.try_clone()?;
            match Lock::within(Duration::ZERO).alone(file) {
                Err(Unheld::Taken) => {
                    tracing::warn!("waiting for another ink-server command on this folder to end");
                    lock.alone(again)
                }
                taken => taken,
            }
        })
    }

    fn held(&self, take: fn(Lock, File) -> Result<Hold, Unheld>) -> exn::Result<Hold, Error> {
        let path = self.root.join("layout.lock");
        let failed = || Error::Keep { path: path.clone() };
        // One that is there is opened to read, which is all a lock needs: a folder that cannot be written is still listed.
        let opened = File::open(&path).or_else(|error| match error.kind() {
            ErrorKind::NotFound => File::options().create(true).append(true).mode(0o600).open(&path),
            _ => Err(error),
        });
        take(self.lock, opened.or_raise(failed)?).map_err(|unheld| match unheld {
            Unheld::Taken => disk::Error::Changing.raise().raise(failed()),
            Unheld::Failed(error) => error.raise().raise(failed()),
        })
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

    #[test]
    fn neither_waits_without_end_for_one_that_is_stopped() {
        let temp = tempfile::tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let layout = || Layout::new(&root).waiting(disk::Lock::within(Duration::from_millis(100)));
        let command = layout().settled().unwrap();
        let refused = layout().upgrading().unwrap_err();
        assert!(crate::Error::changing(&refused), "{refused:?}");
        drop(command);
        let _upgrade = layout().upgrading().unwrap();
        let refused = layout().settled().unwrap_err();
        assert!(crate::Error::changing(&refused), "{refused:?}");
    }
}
