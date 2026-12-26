//! Settings that do not parse hold the site back, which is said first.

use crate::seat::Seat;
use crate::town::{Done, Town};

fn first(done: &Done) -> &str {
    done.err.lines().find(|line| !line.trim().is_empty()).unwrap_or_default()
}

#[test]
fn broken_settings_are_told_of_first_until_they_are_put_right() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let held = "line 2 of _ink.toml is wrong: your site stays as it was until it is right";
    let broken = town.ssh("wren", &["_ink.toml"], b"title = \"a\"\nlook = mono\n");
    assert!(first(&broken).ends_with(held), "{}", broken.err);
    assert!(!broken.err.contains("your site is as it was"), "{}", broken.err);
    let next = town.ssh("wren", &["b.md"], b"B.\n");
    assert!(first(&next).ends_with(held) && !town.has("wren", "/b/"), "{}", next.err);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains(held), "{}", status.out);
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("your site stays as it was");
    let right = town.ssh("wren", &["_ink.toml"], b"look = \"mono\"\n");
    assert!(right.ok() && !right.err.contains("is wrong") && town.has("wren", "/b/"), "{}", right.err);
}

#[test]
fn settings_that_are_not_read_are_told_of_first_without_a_line() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let held = "_ink.toml is wrong: your site stays as it was until it is right";
    let large = format!("title = \"a\"\n{}", "# a long comment\n".repeat(4500));
    for settings in [&b"title = \"\xff\"\n"[..], large.as_bytes()] {
        for (name, text) in [("_ink.toml", settings), ("b.md", b"B.\n".as_slice())] {
            let done = town.ssh("wren", &[name], text);
            assert!(first(&done).ends_with(held) && !done.err.contains("line "), "{}", done.err);
            assert!(!done.err.contains("your site is as it was"), "{}", done.err);
        }
        let status = town.ssh("wren", &["status"], b"");
        assert!(status.out.contains(held), "{}", status.out);
    }
}

#[test]
fn the_line_named_is_one_that_is_written() {
    let town = Town::new();
    for (settings, line) in
        [("title = \"a\"\nx = \"\"\"abc\n\n", 2), ("x = \'\'\'\nabc\nmore\n", 1), ("title = \"a\"\nx = [1,\n\n\n", 2)]
    {
        let done = town.ssh("wren", &["_ink.toml"], settings.as_bytes());
        assert!(first(&done).contains(&format!("line {line} of _ink.toml")), "{settings:?}: {}", done.err);
        assert!(done.err.contains(&format!("_ink.toml:{line}:")), "{settings:?}: {}", done.err);
    }
}

#[test]
fn a_site_that_does_not_build_leaves_the_last_one() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    let done = town.ssh("wren", &["_ink.toml"], b"title = \n");
    assert_eq!(done.code, 1);
    assert!(done.err.contains("site.settings") && done.err.contains("your site stays as it was until"), "{}", done.err);
    assert!(!done.err.contains(town.root()), "a path of the server got out: {}", done.err);
    assert!(town.page("wren", "/hi/").contains("One."));
}
