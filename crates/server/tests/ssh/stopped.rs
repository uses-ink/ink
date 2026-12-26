//! A writer whose folder another program holds and is stopped with.

use std::time::Duration;

use disk::Lock;

use crate::held::Held;
use crate::town::Town;

const SAYS: &str = "something else is changing these files: try again in a moment";

#[test]
fn a_folder_somebody_keeps_is_not_waited_for_without_end() {
    let town = Town::with(|host| host.lock = Lock::within(Duration::from_millis(200)));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert!(town.ssh("wren", &["hi.md"], b"Hi again.\n").ok());
    let wren = "wren".parse().unwrap();
    let held = Held::lock(town.layout.writer(&wren).as_str());
    // Leaving puts the folder away, so what comes after it opens it again.
    for command in [&["undo"][..], &["rm", "hi.md"], &["leave", "wren"], &["ls"]] {
        let done = town.ssh("wren", command, b"");
        assert!(!done.ok() && done.err.contains(SAYS), "{command:?}: {}{}", done.out, done.err);
    }
    drop(held);
    assert_eq!(town.folder("wren")["hi.md"].as_deref(), Some(&b"Hi again.\n"[..]));
    assert!(town.ssh("wren", &["undo"], b"").ok());
}

#[test]
fn the_host_is_told_the_same_when_they_delete_a_writer() {
    let town = Town::with(|host| host.lock = Lock::within(Duration::from_millis(200)));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let wren = "wren".parse().unwrap();
    town.writers.close(&wren).unwrap();
    let held = Held::lock(town.layout.writer(&wren).as_str());
    let refused = town.writers.delete(&wren).unwrap_err();
    let said = format!("{refused:?}");
    assert!(said.contains(SAYS), "{said}");
    drop(held);
    town.writers.delete(&wren).unwrap();
}
