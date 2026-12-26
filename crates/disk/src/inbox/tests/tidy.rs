//! What is in the history once an undo, or a stop, is through with it.

use std::num::NonZeroUsize;
use std::sync::Arc;

use super::{Desk, ROOM, path};
use crate::{Error, Inbox, Places};

fn built(desk: &Desk) {
    let _ = desk.inbox.begin();
    desk.inbox.built().unwrap();
}

/// What the file says now, and what it said before each change.
fn says(desk: &Desk) -> Vec<String> {
    let folders = [desk.root.join("files")].into_iter().chain(desk.inbox.past.all().unwrap());
    folders.map(|folder| std::fs::read_to_string(folder.join("a.md")).unwrap_or_default()).collect()
}

#[test]
fn an_undo_of_several_changes_leaves_no_second_copy_in_the_history() {
    let desk = Desk::new();
    let steps = |n| NonZeroUsize::new(n).unwrap();
    for text in ["one", "two", "three"] {
        desk.send("a.md", text).unwrap();
        built(&desk);
    }
    assert!(desk.inbox.undo(steps(2)).unwrap());
    assert_eq!(says(&desk), ["one", "three", "two", ""]);
    assert_eq!(desk.inbox.further(steps(2)).unwrap(), Some(steps(3)), "three back is before the first");
    assert!(desk.inbox.undo(steps(3)).unwrap());
    assert_eq!(says(&desk), ["", "one", "three", "two"], "each is there once, and none is lost");
    assert_eq!(desk.inbox.further(steps(3)).unwrap(), None, "there is nothing before the first");
}

/// With another there, a stop after the folders changed places would leave two that are copies, and nothing to say of which.
#[test]
fn an_undo_of_several_changes_first_forgets_the_states_that_are_the_folder_as_it_is() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    built(&desk);
    for (from, to) in [("a.md", "b.md"), ("b.md", "a.md")] {
        desk.inbox.rename(&path(from), &path(to), false).unwrap();
        built(&desk);
    }
    assert_eq!(says(&desk), ["one", "", "one", ""]);
    assert!(desk.inbox.undo(NonZeroUsize::new(3).unwrap()).unwrap());
    assert_eq!(says(&desk), ["", "one", ""], "the last of these has it at `b.md`");
}

#[test]
fn changes_that_took_each_other_back_are_not_said_to_be_undone() {
    let desk = Desk::new();
    for text in ["one", "two", "one"] {
        desk.send("a.md", text).unwrap();
        built(&desk);
    }
    let refused = desk.inbox.undo(NonZeroUsize::new(2).unwrap()).unwrap_err();
    assert!(matches!(*refused, Error::Same { .. }));
    assert!(!desk.inbox.due().unwrap());
    assert_eq!(says(&desk), ["one", "two", "one", ""]);
}

#[test]
fn a_change_that_a_stop_kept_from_coming_is_no_step() {
    let mut desk = Desk::new();
    for text in ["one", "two"] {
        desk.send("a.md", text).unwrap();
        built(&desk);
    }
    // As the first change after a build does, and then nothing.
    desk.inbox.keep().unwrap();
    assert_eq!(says(&desk), ["two", "two", "one", ""]);
    let half = desk.root.join("before/older/gone");
    std::fs::create_dir(&half).unwrap();
    desk.inbox = Arc::new(Inbox::open(Places::under(&desk.root), ROOM).unwrap());
    assert_eq!(says(&desk), ["two", "one", ""]);
    assert!(!half.exists());
    // A folder with nothing in it is a change all the same.
    desk.inbox.folder(&path("notes")).unwrap();
    built(&desk);
    desk.inbox = Arc::new(Inbox::open(Places::under(&desk.root), ROOM).unwrap());
    assert_eq!(says(&desk), ["two", "two", "one", ""]);
}

#[test]
fn what_fails_takes_no_step() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    desk.send("d/b.md", "two").unwrap();
    built(&desk);
    let steps = desk.inbox.history().unwrap().len();
    desk.send("a.md/z", "under a file").unwrap_err();
    desk.inbox.rename(&path("d"), &path("d/e"), false).unwrap_err();
    assert_eq!(desk.inbox.history().unwrap().len(), steps);
}

#[test]
fn a_name_that_is_no_text_takes_nothing_else_from_its_writer() {
    use std::os::unix::ffi::OsStrExt as _;

    let mut desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    built(&desk);
    let odd = |folder: &str| desk.root.join(folder).as_std_path().join(std::ffi::OsStr::from_bytes(b"b\xff.md"));
    let (here, kept) = (odd("files"), odd("before/kept"));
    std::fs::write(&here, "the host's").unwrap();
    std::fs::create_dir(here.with_file_name("in\nside")).unwrap();
    desk.inbox = Arc::new(Inbox::open(Places::under(&desk.root), ROOM).unwrap());
    let names = Inbox::odd(&desk.root.join("files")).unwrap();
    assert!(names.len() == 2 && names.iter().any(|name| name == "b\u{fffd}.md"), "{names:?}");
    desk.send("a.md", "two").unwrap();
    built(&desk);
    assert_eq!(desk.inbox.history().unwrap().len(), 2);
    assert!(desk.inbox.undo(NonZeroUsize::new(2).unwrap()).unwrap());
    assert_eq!(says(&desk), ["", "two", "one"]);
    assert!(!here.exists() && kept.exists(), "it goes back with the rest");
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert_eq!(std::fs::read_to_string(here).unwrap(), "the host's");
}
