use std::num::NonZeroUsize;
use std::time::Duration;

use super::{Desk, ROOM, path};
use crate::{Error, Inbox, Lock, Places};

#[test]
fn one_that_is_shut_takes_nothing_more() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let mut late = desk.inbox.draft(&path("b.md")).unwrap();
    late.write(0, b"two").unwrap();
    desk.inbox.shut();
    let refused = [
        late.keep(),
        desk.inbox.draft(&path("c.md")).map(drop),
        desk.inbox.folder(&path("d")),
        desk.inbox.remove(&path("a.md")),
        desk.inbox.rename(&path("a.md"), &path("e.md"), true),
    ];
    for refused in refused {
        assert!(matches!(*refused.unwrap_err(), Error::Shut { .. }));
    }
    assert_eq!(desk.held(), (1, 3));
}

#[test]
fn one_that_is_shut_does_not_say_that_what_came_after_it_was_built() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.inbox.shut();
    desk.inbox.built().unwrap();
    assert!(desk.root.join("due").exists());
}

/// The host's commands are other programs, and say nothing to the one this is in.
#[test]
fn one_whose_files_were_deleted_by_another_program_brings_nothing_back() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let _ = desk.inbox.begin();
    desk.inbox.built().unwrap();
    let places = Places::under(&desk.root);
    let hold = places.hold().unwrap();
    std::thread::scope(|scope| {
        // They wait for the lock, or come after it.
        let undo = scope.spawn(|| desk.inbox.undo(NonZeroUsize::MIN));
        let made = scope.spawn(|| desk.inbox.folder(&path("d")));
        for folder in [&places.files, &places.before] {
            std::fs::remove_dir_all(folder).unwrap();
        }
        drop(hold);
        for refused in [undo.join().unwrap().map(drop), made.join().unwrap()] {
            assert!(matches!(*refused.unwrap_err(), Error::Shut { .. }));
        }
    });
    assert!(![&places.files, &places.before, &places.due].into_iter().any(|place| place.exists()));
}

#[test]
fn files_that_another_program_keeps_are_left_as_they_are() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let mut places = Places::under(&desk.root);
    places.lock = Lock::within(Duration::from_millis(50));
    let kept = places.hold().unwrap();
    let refused = Inbox::open(places, ROOM).map(drop).unwrap_err();
    assert!(matches!(*refused, Error::Changing));
    drop(kept);
}
