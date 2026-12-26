//! An upgrade and the host's commands, one at a time.

use std::fs::File;
use std::time::Duration;

use camino::Utf8PathBuf;

use super::{Error, Layout, Upgrade, Upgrades, old};

#[test]
fn no_command_has_the_folder_while_an_upgrade_runs() {
    const WATCHED: Upgrades = Upgrades(&[Upgrade {
        what: "nothing",
        run: |layout| {
            let lock = File::open(layout.root().join("layout.lock")).unwrap();
            assert!(lock.try_lock_shared().is_err(), "the upgrade runs without its lock");
            Ok(())
        },
    }]);
    let temp = tempfile::tempdir().unwrap();
    WATCHED.bring(&old(&temp)).unwrap();
}

#[test]
fn a_command_that_waited_looks_at_the_number_again() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    std::fs::create_dir_all(layout.root()).unwrap();
    drop(layout.settled().unwrap());
    let upgrade = layout.upgrading().unwrap();
    std::thread::scope(|scope| {
        let command = scope.spawn(|| Layout::new(layout.root()).settled());
        // Long enough for it to have looked once, and to be waiting.
        std::thread::sleep(Duration::from_millis(100));
        std::fs::write(layout.root().join("layout"), r#"{"layout":9}"#).unwrap();
        drop(upgrade);
        let refused = command.join().unwrap().map(drop).unwrap_err();
        assert!(matches!(*refused, Error::Newer { .. }), "{refused:?}");
    });
}
