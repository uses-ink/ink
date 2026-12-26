//! What a visit leaves out: all but one screen of the first page, and keys that would be refused.

use axum::http::header;

use super::town;
use crate::seat::Seat;
use crate::stats::ask;
use crate::town::Town;

#[test]
fn the_first_page_keeps_to_one_screen_once_someone_reads() {
    let town = town();
    for name in ["b.md", "c.md", "d.md"] {
        assert!(town.ssh("wren", &[name], b"Hi.\n").ok());
    }
    assert!(town.ssh("wren", &["e.md"], b"[It](gone.md).\n").ok());
    ask(&town, "/hi/", &[(header::REFERER, "https://news.test/")]);
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    let seen = seat.see("is live");
    // How to send and the last changes, under the row of who read it: the fifth is a key away.
    assert!(seen.contains("1 read in 30 days") && !seen.contains("today"), "{seen}");
    assert!(seen.contains("to fix") && seen.contains("rsync") && seen.matches("just now").count() == 4, "{seen}");
}

#[test]
fn a_key_is_told_only_for_a_row_it_does_something_with() {
    let town = Town::with(|host| host.terms.keys = 3);
    town.admit("wren", "second");
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    let seen = seat.press("5").see("a add one");
    assert!(seen.contains("r rename") && !seen.contains("d remove"), "{seen}");
    seat.press("j").see("d remove");
    seat.press("d").see("remove computer-1?");
    let full = Town::with(|host| host.terms.keys = 1);
    let mut seat = Seat::new(&full, "wren", "xterm-256color");
    let seen = seat.press("5").see("r rename");
    assert!(!seen.contains("a add one"), "{seen}");
}
