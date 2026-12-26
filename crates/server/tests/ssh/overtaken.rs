//! What somebody sent and another build than theirs took in.

use std::fs::File;

use crate::soon::soon;
use crate::town::Town;
use crate::undone::gated;

#[test]
fn whoever_sent_a_file_is_told_of_it_whichever_build_took_it_in() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(gated(host)));
    let gate = kept.as_ref().unwrap().0.path().join("gate");
    assert!(std::process::Command::new("mkfifo").arg(&gate).status().unwrap().success());
    let [first, second] = std::thread::scope(|scope| {
        let first = scope.spawn(|| town.ssh("wren", &["a.md"], b"A.\n"));
        // Opens once a builder waits with the order in hand, before it reads the folder.
        let held = File::create(&gate).unwrap();
        let second = scope.spawn(|| town.ssh("wren", &["hi.md"], b"[Gone](gone.md).\n"));
        soon("nothing came", || town.holds("wren", "hi.md"));
        drop(held);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert!(first.ok() && first.err.contains("hi.md"), "it was not taken in: {}", first.err);
    assert!(second.ok() && second.err.contains("http://wren.localhost/hi/ in "), "{}", second.err);
    assert!(second.err.contains("+ hi.md") && second.err.contains("gone.md"), "{}", second.err);
    assert!(!second.err.contains("a.md"), "that is not theirs: {}", second.err);
}
