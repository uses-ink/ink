//! What the binary says, whole: every help screen, report and failure, as a terminal and a pipe get it.

#![cfg(test)]

use std::path::Path;
use std::process::Command;

use insta_cmd::assert_cmd_snapshot;

#[path = "replies/ci.rs"]
mod ci;
#[cfg(target_os = "linux")]
#[path = "replies/hand.rs"]
mod hand;
// What a server runs, tried as it runs it: on linux.
#[cfg(target_os = "linux")]
#[path = "replies/press.rs"]
mod press;
#[path = "replies/preview.rs"]
mod preview;
#[cfg(target_os = "linux")]
#[path = "replies/shrink.rs"]
mod shrink;
#[path = "replies/start.rs"]
mod start;
#[path = "replies/told.rs"]
mod told;

/// A folder with one of each thing a report says.
struct Place(tempfile::TempDir);

impl Place {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("notes");
        std::fs::create_dir(&folder).unwrap();
        for (name, text) in [
            ("2026-12-18-canal.md", "# The canal\n\nSee [gears](geers.md).\n"),
            ("gears.md", "---\ntitel: Gears\n---\nTeeth.\n"),
            ("plan.md", "---\ndraft: true\n---\nNot yet.\n"),
            ("deck.docx", "x"),
            ("_ink.toml", "title = \"wren\"\n"),
        ] {
            std::fs::write(folder.join(name), text).unwrap();
        }
        Self(temp)
    }

    fn ink(&self, words: &[&str]) -> Command {
        let mut ink = Command::new(env!("CARGO_BIN_EXE_ink"));
        ink.args(words).current_dir(self.0.path()).env_clear();
        ink
    }

    fn path(&self) -> &Path {
        self.0.path()
    }
}

#[test]
fn help() {
    let place = Place::new();
    for command in ["ink", "new", "build", "check", "serve", "import", "explain", "completions", "man"] {
        let words = if command == "ink" { vec!["--help"] } else { vec![command, "--help"] };
        assert_cmd_snapshot!(format!("help-{command}"), place.ink(&words));
    }
    assert_cmd_snapshot!("help-build-short", place.ink(&["build", "-h"]));
    assert_cmd_snapshot!("help-check-short", place.ink(&["check", "-h"]));
}

/// The terminal nobody made larger.
const ROWS: usize = 24;

#[test]
fn the_short_help_of_each_command_fits_a_screen() {
    let place = Place::new();
    let commands = ["new", "build", "check", "serve", "import", "explain", "completions", "man"];
    for words in std::iter::once(vec!["-h"]).chain(commands.map(|command| vec![command, "-h"])) {
        let said = place.ink(&words).env("COLUMNS", "80").output().unwrap().stdout;
        let said = String::from_utf8_lossy(&said);
        assert!(said.lines().count() < ROWS && !said.contains("--max-"), "{words:?}:\n{said}");
    }
}

#[test]
fn a_report() {
    let place = Place::new();
    assert_cmd_snapshot!("check", place.ink(&["check", "notes", "--cache", "cache"]));
    assert_cmd_snapshot!(
        "check-coloured",
        place.ink(&["check", "notes", "--cache", "cache"]).env("CLICOLOR_FORCE", "1")
    );
    assert_cmd_snapshot!("check-json", place.ink(&["check", "notes", "--cache", "cache", "--json"]));
}

/// Each has a note, and letters of three bytes where one who counts lines or bytes in another way would point.
#[test]
fn a_note_is_drawn_whatever_ends_the_lines_and_begins_the_file() {
    let place = Place::new();
    for (name, text) in [
        ("notes/old-mac.md", "one\rsee [a](nope.md)\n三三三三三三三三三三\n"),
        ("notes/notepad.md", "\u{feff}---\r\ntitle: 三三\r\ntitel: 三三三\r\n---\r\nHi.\r\n"),
        ("notes/trips/_ink.toml", "\u{feff}\"三三三三\" = 1\n"),
    ] {
        let file = place.path().join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    assert_cmd_snapshot!("check-ends", place.ink(&["check", "notes", "--cache", "cache"]));
}

#[test]
fn a_build() {
    let place = Place::new();
    let build = ["build", "notes", "--address", "https://wren.uses.ink", "--cache", "cache", "--json"];
    assert_cmd_snapshot!("build-json", place.ink(&build));
    assert!(place.path().join("public/gears/index.html").is_file());
}

// A mac has no file that is always full.
#[cfg(target_os = "linux")]
#[test]
fn a_reply_cut_short_is_a_failure() {
    let place = Place::new();
    let full = std::fs::File::options().write(true).open("/dev/full").unwrap();
    let done = place.ink(&["check", "notes", "--cache", "cache", "--json"]).stdout(full).output().unwrap();
    assert_eq!(done.status.code(), Some(3), "{}", String::from_utf8_lossy(&done.stderr));
}

/// What goes wrong around a build: the code of each is on its first line.
#[cfg(target_os = "linux")]
#[test]
fn what_a_command_needs_is_named_when_it_is_missing() {
    let place = Place::new();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port().to_string();
    let full = || std::fs::File::options().write(true).open("/dev/full").unwrap();
    for (words, code) in [
        (&["serve", "notes", "--cache", "cache", "--port", &port][..], "cli.serve"),
        (&["explain", "ink.link.missing"], "cli.reply"),
    ] {
        let done = place.ink(words).stdout(full()).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.code() == Some(3) && said.contains(&format!("error[{code}]")), "{words:?}: {said}");
    }
}

#[test]
fn an_import() {
    let place = Place::new();
    let old = place.path().join("old");
    std::fs::create_dir_all(old.join("_posts")).unwrap();
    std::fs::write(old.join("_config.yml"), "title: gears\n").unwrap();
    std::fs::write(old.join("_posts/2026-01-02-hi.md"), "---\nlayout: post\n---\nhi\n").unwrap();
    assert_cmd_snapshot!("import", place.ink(&["import", "old", "blog"]));
    assert_eq!(std::fs::read_to_string(place.path().join("blog/_ink.toml")).unwrap(), "title = \"gears\"\n");
    assert_cmd_snapshot!("import-taken", place.ink(&["import", "old", "blog"]));
    assert_cmd_snapshot!("import-unknown", place.ink(&["import", "notes", "other"]));
    std::fs::write(old.join("_config.yml"), "a: b: c\n").unwrap();
    let done = place.ink(&["import", "old", "bare"]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(said.contains("_config.yml has a mistake: none of its settings came"), "{said}");
    assert_cmd_snapshot!("import-inside", place.ink(&["import", "old", "old/blog"]));
    assert!(!old.join("blog").exists(), "what is imported is left as it is");
}

#[test]
fn an_explanation() {
    let place = Place::new();
    assert_cmd_snapshot!("explain", place.ink(&["explain", "ink.link.missing"]));
    assert_cmd_snapshot!("explain-long", place.ink(&["explain", "ink.code.big"]));
    assert_cmd_snapshot!("explain-all", place.ink(&["explain"]));
}

#[test]
fn failures() {
    let place = Place::new();
    assert_cmd_snapshot!("no-folder", place.ink(&["check", "gone", "--cache", "cache"]));
    assert_cmd_snapshot!("no-folder-to-serve", place.ink(&["serve", "gone", "--port", "0", "--cache", "cache"]));
    assert_cmd_snapshot!("no-code", place.ink(&["explain", "ink.nothing"]));
    assert_cmd_snapshot!("near-code", place.ink(&["explain", "ink.link.mising"]));
    assert_cmd_snapshot!("bad-address", place.ink(&["build", "notes", "--address", "wren", "--cache", "cache"]));
    std::fs::write(place.path().join("notes/_ink.toml"), "title = \n").unwrap();
    assert_cmd_snapshot!("bad-settings", place.ink(&["check", "notes", "--cache", "cache"]));
    assert_cmd_snapshot!(
        "bad-settings-coloured",
        place.ink(&["check", "notes", "--cache", "cache"]).env("CLICOLOR_FORCE", "1")
    );
    std::fs::remove_file(place.path().join("notes/_ink.toml")).unwrap();
    std::fs::create_dir(place.path().join("mine")).unwrap();
    std::fs::write(place.path().join("mine/letter.txt"), "dear").unwrap();
    let build = ["build", "notes", "--address", "https://wren.uses.ink", "--cache", "cache", "--out", "mine"];
    assert_cmd_snapshot!("not-ours", place.ink(&build));
    assert!(place.path().join("mine/letter.txt").exists());
    for n in 0..site::Limits::HOSTED.files {
        std::fs::write(place.path().join(format!("notes/{n}.txt")), "").unwrap();
    }
    assert_cmd_snapshot!("too-many", place.ink(&["check", "notes", "--cache", "cache"]));
    let free = ["build", "notes", "--address", "https://wren.uses.ink", "--cache", "cache", "--no-limits"];
    let done = place.ink(&free).output().unwrap();
    assert!(done.status.success(), "more files than a hosted folder: {}", String::from_utf8_lossy(&done.stderr));
}
