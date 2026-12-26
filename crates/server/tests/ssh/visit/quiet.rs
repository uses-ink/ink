//! What a visit leaves out: all but one screen of the first page, and keys that would be refused.

use axum::http::header;

use super::town;
use crate::seat::Seat;
use crate::stats::ask;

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
    // How to send and the whole list of changes, under the row of who read it.
    assert!(seen.contains("1 read in 30 days") && !seen.contains("today"), "{seen}");
    assert!(seen.contains("to fix") && seen.contains("rsync") && seen.matches("just now").count() == 5, "{seen}");
}
