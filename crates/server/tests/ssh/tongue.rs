//! A site that does not say its language is told which line says it.

use crate::town::Town;

const LINE: &str = "lang = \"en\"";

#[test]
fn a_site_without_a_language_is_told_the_line_once_and_in_status_until_it_is_set() {
    let town = Town::new();
    let first = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(first.err.contains("next") && first.err.contains(LINE) && first.err.contains("_ink.toml"), "{}", first.err);
    let second = town.ssh("wren", &["b.md"], b"B.\n");
    assert!(!second.err.contains(LINE), "once: {}", second.err);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains(LINE), "{}", status.out);
    assert!(town.ssh("wren", &["_ink.toml"], b"lang = \"fr\"\n").ok());
    let status = town.ssh("wren", &["status"], b"");
    assert!(!status.out.contains(LINE), "{}", status.out);
}
