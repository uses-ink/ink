//! A site that does not say its language is told which line says it.

use crate::town::Town;

const LINE: &str = "the language you write in";

#[test]
fn a_site_without_a_language_is_told_the_line_once_and_in_status_until_it_is_set() {
    let town = Town::new();
    let first = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(first.err.contains("next") && first.err.contains(LINE) && first.err.contains("_ink.toml"), "{}", first.err);
    assert!(first.err.contains("lang = \"...\""), "no value to copy: {}", first.err);
    let second = town.ssh("wren", &["b.md"], b"B.\n");
    assert!(!second.err.contains(LINE), "once: {}", second.err);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains(LINE), "{}", status.out);
    assert!(town.ssh("wren", &["_ink.toml"], b"lang = \"fr\"\n").ok());
    let status = town.ssh("wren", &["status"], b"");
    assert!(!status.out.contains(LINE), "{}", status.out);
}

#[test]
fn the_language_its_pages_say_is_the_line_offered_when_they_say_one() {
    let french = b"---\nlang: fr\n---\nSalut.\n";
    let done = Town::new().ssh("wren", &["hi.md"], french);
    assert!(
        done.err.contains("lang = \"fr\"  in _ink.toml: what you write in") && !done.err.contains("lang = \"en\""),
        "{}",
        done.err
    );
    let town = Town::new();
    town.write("blog/a.md", "---\nlang: fr\n---\nSalut.\n");
    town.write("blog/b.md", "---\nlang: de\n---\nHallo.\n");
    let done = town.rsync("wren", &["-r", "blog/"], "/");
    assert!(done.err.contains(LINE) && done.err.contains("lang = \"...\""), "{}", done.err);
}

#[test]
fn one_page_that_names_no_language_leaves_the_line_without_a_value() {
    let town = Town::new();
    town.write("blog/a.md", "---\nlang: fr\n---\nSalut.\n");
    town.write("blog/b.md", "Hello.\n");
    let done = town.rsync("wren", &["-r", "blog/"], "/");
    assert!(done.err.contains(LINE) && !done.err.contains("\"fr\""), "{}", done.err);
}

#[test]
fn the_line_without_a_value_holds_nothing_back_when_typed_as_shown() {
    let town = Town::new();
    let first = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(first.err.contains("lang = \"...\"  in _ink.toml: the language you write in"), "{}", first.err);
    let done = town.ssh("wren", &["_ink.toml"], b"lang = \"...\"\n");
    assert!(done.ok() && !done.err.contains("stays as it was"), "{}", done.err);
    assert!(town.ssh("wren", &["b.md"], b"B.\n").ok());
    assert!(town.page("wren", "/b/").contains("B."));
}
