use std::num::NonZeroUsize;
use std::sync::Arc;

use camino::Utf8PathBuf;

use super::{Desk, ROOM, path, why};
use crate::{Error, Held, Inbox, Places, Room};

#[test]
fn drafts_inside_the_files_are_refused_before_anything_is_deleted() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let files = desk.root.join("files");
    for drafts in [files.clone(), desk.root.clone(), files.join("drafts")] {
        let places = Places { drafts, ..Places::under(&desk.root) };
        assert!(matches!(why(Inbox::open(places, ROOM)), Error::Nested { .. }));
    }
    assert_eq!(desk.read("a.md"), "one");
}

#[test]
fn nothing_more_is_taken_when_the_disk_has_none_to_spare() {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    let inbox = Arc::new(Inbox::open(Places::under(&root), Room { spare: u64::MAX, ..ROOM }).unwrap());
    let mut draft = inbox.draft(&path("a.md")).unwrap();
    assert_eq!(why(draft.write(0, b"a")), Error::Short);
    drop(draft);
    assert_eq!(inbox.held(), Held::default(), "what was refused takes no room");
    let mut draft = inbox.draft(&path("b.md")).unwrap();
    assert_eq!(why(draft.write(0, b"b")), Error::Short);
    // Under `cargo test` others count along.
    assert!(crate::Draft::turned_away() >= 2);
}

/// Else another session would open the folder a second time, and delete what is being sent to the first.
#[test]
fn a_folder_being_put_back_is_the_same_one_to_others() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.inbox.built().unwrap();
    desk.send("a.md", "two").unwrap();
    let files = desk.root.join("files");
    std::thread::scope(|scope| {
        let undo = scope.spawn(|| (0..200).all(|_| desk.inbox.undo(NonZeroUsize::MIN).unwrap()));
        while !undo.is_finished() {
            assert!(desk.inbox.stands(&files), "it was taken for another");
        }
        assert!(undo.join().unwrap());
    });
}

/// Else two would hold the same writer: one the folder that was taken away, one what is there now.
#[test]
fn a_lock_waited_for_is_that_of_the_folder_at_the_name_now() {
    let temp = tempfile::tempdir().unwrap();
    let writer = Utf8PathBuf::from_path_buf(temp.path().join("wren")).unwrap();
    std::fs::create_dir(&writer).unwrap();
    let places = Places::under(&writer);
    let first = places.hold().unwrap();
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| places.hold().unwrap());
        // Long enough for it to have opened the folder that is about to go.
        std::thread::sleep(std::time::Duration::from_millis(100));
        std::fs::remove_dir(&writer).unwrap();
        std::fs::create_dir(&writer).unwrap();
        drop(first);
        let second = waiting.join().unwrap();
        assert!(std::fs::File::open(&writer).unwrap().try_lock().is_err(), "it holds the folder that is gone");
        drop(second);
    });
}
