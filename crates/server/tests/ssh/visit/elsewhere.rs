//! What a visit says of what is done from another computer meanwhile.

use super::town;
use crate::seat::Seat;

#[test]
fn one_who_reads_a_file_is_told_that_it_changed_and_nothing_moves() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2\r").see("From a pipe.");
    assert!(town.ssh("wren", &["hi.md"], b"# Hi\n\nFrom another one.\n").ok());
    let told = seat.see("changed from another computer: esc shows it");
    assert!(told.contains("From a pipe.") && !told.contains("another one"), "{told}");
    // It is said as long as it is so, and a file that comes before theirs does not take its place.
    assert!(town.ssh("wren", &["a.md"], b"First.\n").ok());
    seat.press("j").see("esc shows it");
    let now = seat.press("\x1b").see("From another one.");
    assert!(now.contains("q back") && !now.contains("another computer"), "{now}");
    seat.press("d").see("delete hi.md?");
    assert!(town.ssh("wren", &["rm", "hi.md"], b"").ok());
    let asked = seat.see("moved or deleted from another computer: esc goes back");
    assert!(asked.contains("delete hi.md?") && asked.contains("From another one."), "{asked}");
    let now = seat.press("\x1b").see("q leave");
    assert!(!now.contains("hi.md") && !now.contains("another computer"), "{now}");
}
