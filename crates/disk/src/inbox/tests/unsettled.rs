//! An undo on a disk that will not be waited for, or that takes its time.

use std::num::NonZeroUsize;
use std::os::unix::fs::MetadataExt as _;
use std::process::Command;
use std::sync::Arc;

use camino::Utf8PathBuf;

use super::{Desk, Inbox, Places, ROOM};

/// Where the process whose disk fails is told the folder.
const ROOT: &str = "INK_TEST_UNSETTLED";

/// What runs under `strace`; by itself it has nothing to do.
#[test]
#[expect(clippy::disallowed_methods, reason = "this is how one process tells the next, in a test")]
fn the_one_whose_disk_fails() {
    if let Ok(root) = std::env::var(ROOT) {
        let inbox = Arc::new(Inbox::open(Places::under(&Utf8PathBuf::from(root)), ROOM).unwrap());
        assert!(inbox.undo(NonZeroUsize::MIN).unwrap());
    }
}

#[test]
fn an_undo_that_is_done_is_no_failure_though_the_disk_cannot_be_waited_for() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.send("a.md", "two").unwrap();
    let seen = desk.root.join("seen");
    let ended = Command::new("strace")
        .args(["-f", "-qq", "-o", seen.as_str(), "-P", desk.root.join("before").as_str()])
        .args(["-e", "trace=fsync", "-e", "inject=fsync:error=EIO"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "inbox::tests::unsettled::the_one_whose_disk_fails", "--test-threads=1"])
        .env(ROOT, &desk.root)
        .output()
        .expect("this test needs strace");
    assert!(std::fs::read_to_string(seen).unwrap().contains("INJECTED"), "the disk was waited for all the same");
    assert!(ended.status.success(), "{ended:?}");
    assert_eq!(std::fs::read_to_string(desk.root.join("files/a.md")).unwrap(), "one");
}

/// What runs under `strace`, which holds the undo between the swap and what it does next.
#[test]
#[expect(clippy::disallowed_methods, reason = "this is how one process tells the next, in a test")]
fn the_one_whose_disk_is_slow() {
    if let Ok(root) = std::env::var(ROOT) {
        let inbox = Arc::new(Inbox::open(Places::under(&Utf8PathBuf::from(&root)), ROOM).unwrap());
        let folder = || std::fs::metadata(format!("{root}/files")).unwrap().ino();
        let before = folder();
        std::thread::scope(|scope| {
            scope.spawn(|| assert!(inbox.undo(NonZeroUsize::MIN).unwrap()));
            while folder() == before {
                std::thread::yield_now();
            }
            assert_eq!(inbox.id().unwrap().1, folder(), "the folder is another, and the inbox says it is not");
        });
    }
}

/// A builder that may not read the folder any more asks this whether it was undone under it.
#[test]
fn the_folder_is_the_new_one_to_whoever_has_seen_it_swapped() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.send("a.md", "two").unwrap();
    let ended = Command::new("strace")
        .args(["-f", "-qq", "-o", "/dev/null"])
        .args(["-e", "trace=utimensat", "-e", "inject=utimensat:delay_enter=500000"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "inbox::tests::unsettled::the_one_whose_disk_is_slow", "--test-threads=1"])
        .env(ROOT, &desk.root)
        .output()
        .expect("this test needs strace");
    assert!(ended.status.success(), "{ended:?}");
}

/// What runs under `strace`, on a system that swaps no folders and fails as the old one is put away.
#[test]
#[expect(clippy::disallowed_methods, reason = "this is how one process tells the next, in a test")]
fn the_one_that_cannot_swap() {
    if let Ok(root) = std::env::var(ROOT) {
        let inbox = Arc::new(Inbox::open(Places::under(&Utf8PathBuf::from(&root)), ROOM).unwrap());
        assert!(inbox.undo(NonZeroUsize::MIN).unwrap());
        assert_eq!(inbox.id().unwrap().1, std::fs::metadata(format!("{root}/files")).unwrap().ino());
    }
}

#[test]
fn an_undo_is_done_once_the_folders_have_changed_places_by_three_names() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.send("a.md", "two").unwrap();
    let seen = desk.root.join("seen");
    let ended = Command::new("strace")
        .args(["-f", "-qq", "-o", seen.as_str(), "-e", "trace=?rename,?renameat,renameat2"])
        .args(["-e", "inject=renameat2:error=EINVAL", "-e", "inject=?rename,?renameat:error=EIO:when=3"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", "inbox::tests::unsettled::the_one_that_cannot_swap", "--test-threads=1"])
        .env(ROOT, &desk.root)
        .output()
        .expect("this test needs strace");
    assert!(std::fs::read_to_string(seen).unwrap().contains("EIO"), "no rename failed");
    assert!(ended.status.success(), "{ended:?}");
    assert_eq!(std::fs::read_to_string(desk.root.join("files/a.md")).unwrap(), "one");
}
