//! What no rsync sends: a client written by hand, in the oldest protocol, which wraps nothing in frames.

#![cfg(test)]

#[path = "hostile/desk.rs"]
mod desk;
#[path = "hostile/said.rs"]
mod said;

use desk::Desk;
use ink_rsync::{Error, Note};
use proptest::prelude::*;
use said::{DONE, Said};

/// An upload of two files with nothing wrong in it.
fn right() -> Said {
    let listed = Said::hello().file("a.md", 4).file("b.md", 4).listed(0);
    listed.sent(1, "One.", "One.").sent(2, "Two.", "Two.").bye()
}

#[test]
fn an_upload_is_kept_and_what_is_not_in_it_deleted() {
    let desk = Desk::new();
    let (tally, ended) = desk.send(&right().0);
    assert_eq!((tally.changed, tally.short, tally.notes, ended), (true, false, vec![], Ok(())));
    assert_eq!(desk.names(), ["a.md", "b.md"]);
}

#[test]
fn one_cut_off_keeps_what_was_whole_and_deletes_nothing() {
    let desk = Desk::new();
    let mut said = right().0;
    said.truncate(said.len() - 30);
    let (tally, ended) = desk.send(&said);
    assert_eq!((tally.changed, ended), (true, Err(Error::Gone)));
    assert_eq!(desk.names(), ["a.md", "old.md"]);
}

#[test]
fn nothing_is_deleted_when_the_client_could_not_read_all() {
    let desk = Desk::new();
    let (tally, ended) = desk.send(&Said::hello().file("a.md", 4).listed(1).sent(1, "One.", "One.").bye().0);
    assert!(tally.short);
    assert_eq!(tally.notes, [Note::Unread]);
    assert_eq!((desk.names(), ended), (vec!["a.md".to_owned(), "old.md".to_owned()], Ok(())));
}

#[test]
fn a_file_that_comes_out_wrong_twice_is_not_kept() {
    let desk = Desk::new();
    let listed = Said::hello().file("a.md", 4).file("old.md", 9).listed(0);
    let wrong = listed.sent(1, "One.", "Two.").int(DONE).sent(1, "One.", "Two.").int(DONE);
    let (tally, ended) = desk.send(&wrong.0);
    assert_eq!((tally.short, ended), (true, Ok(())));
    assert_eq!(tally.notes, [Note::Changed("a.md".parse().unwrap())]);
    assert_eq!(desk.names(), ["old.md"]);
}

#[test]
fn what_makes_no_sense_ends_it_and_reaches_nothing() {
    let listed = || Said::hello().file("a.md", 4).listed(0);
    let block = |count, length, at: i32| listed().int(1).int(count).int(length).int(2).int(0).int(at);
    let mut ends = Vec::new();
    for (what, said) in [
        ("a way out", Said::hello().file("../x.md", 1).listed(0)),
        ("a way out below", Said::hello().file("a/../../x.md", 1).listed(0)),
        ("the top", Said::hello().file("/etc/x", 1).listed(0)),
        ("no kind", Said::hello().entry("x", 1, 0o644).listed(0)),
        ("a size below zero", Said::hello().file("x", -2).listed(0)),
        ("a file past the list", listed().sent(2, "x", "x")),
        ("a folder as a file", listed().sent(0, "x", "x")),
        ("a file below zero", listed().sent(-9, "x", "x")),
        ("a block of no file", block(0, 0, -1)),
        ("a block past the last", block(3, 700, -4)),
        ("a block below zero", block(-1, 700, -1)),
        ("a block without end", block(1, i32::MAX, -1)),
        ("a file it was not asked for", listed().sent(1, "One.", "One.").sent(1, "One.", "One.")),
        ("a file without end", listed().sent(1, &"x".repeat(1001), "")),
        ("an old version", Said::default().int(20)),
    ] {
        let desk = Desk::new();
        let (tally, ended) = desk.send(&said.0);
        ends.push(format!("{what}: {}", ended.unwrap_err()));
        assert!(desk.names().contains(&"old.md".to_owned()), "{what}: {tally:?}");
    }
    insta::assert_snapshot!(ends.join("\n"));
}

#[test]
fn more_than_there_is_room_for_is_refused() {
    let desk = Desk::new();
    let many = (0..6).fold(Said::hello(), |said, at| said.file(&format!("{at}.md"), 1)).listed(0);
    assert!(matches!(desk.send(&many.0).1, Err(Error::Many { limit: 5 })));
    let long = (0..9).fold(Said::hello(), |said, _| said.file(&"x".repeat(200), 1)).listed(0);
    assert_eq!(desk.send(&long.0).1, Err(Error::Long));
    assert_eq!(desk.names(), ["old.md"]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ProptestConfig::default().cases.max(200)))]

    /// A session with a few bytes changed ends, breaks nothing, and leaves nothing beside the folder.
    #[test]
    fn a_broken_session_ends(changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4)) {
        let desk = Desk::new();
        let mut said = right().0;
        for (at, byte) in changes {
            *at.get_mut(&mut said) = byte;
        }
        let _ = desk.send(&said);
        desk.names();
        prop_assert!(desk.inbox.held().files <= 5);
    }
}
