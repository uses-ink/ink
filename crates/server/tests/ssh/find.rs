//! Which files of a folder have some words, for the writer alone.

use std::time::Duration;

use ink_server::Allowance;

use crate::town::Town;

const ALLOWANCE: Allowance = Allowance { share: 100, wait: Duration::from_secs(5), room: 9, most: 1 << 20 };

fn town(files: &[(&str, &[u8])]) -> Town {
    let town = Town::with(|host| host.searches = Some(ALLOWANCE));
    for (name, text) in files {
        let slashed = format!("/{name}");
        let sent = town.ssh("wren", &[&slashed], text);
        assert!(town.ssh("wren", &["ls", name], b"").ok(), "{name}: {}", sent.err);
    }
    town
}

#[test]
fn a_writer_finds_words_in_all_they_sent_with_the_line_they_are_on() {
    let long = "word ".repeat(40);
    let town = town(&[
        ("2024-03-03-a-bad-sunday.md", b"# A bad Sunday\n\nThe bottom bracket was stuck,\nand no oil.\n"),
        ("ideas/chain.md", format!("---\ndraft: true\n---\n{long} \x1b[31m Oil, then the Bracket {long}\n").as_bytes()),
        ("_notes.md", b"Bracket. Oil.\n"),
        ("table.csv", b"bracket,1\noil,2\n"),
        ("bracket.txt", b"oil\n"),
        ("other.md", b"A bracket.\n"),
        ("photo.png", b"\x89PNG\r\n\x1a\n bracket oil"),
    ]);
    let found = town.ssh("wren", &["find", "bracket", "oil"], b"");
    assert!(found.ok(), "{}", found.err);
    insta::assert_snapshot!(found.out);
    for same in ["search", "grep", "grep -ri"] {
        let asked: Vec<&str> = same.split(' ').chain(["bracket", "oil"]).collect();
        assert_eq!(town.ssh("wren", &asked, b"").out, found.out, "{same}");
    }
}

#[test]
fn what_is_not_there_is_said() {
    let town = town(&[("a.md", b"Start.\n")]);
    let said = |words: &[&str]| {
        let done = town.ssh("wren", words, b"");
        (done.ok(), done.out + &done.err)
    };
    let (ok, none) = said(&["find", "oil"]);
    assert!(!ok && none.contains("oil: none of your files has it"), "{none}");
    let (ok, blank) = said(&["find"]);
    assert!(!ok && blank.contains("find what? like find bracket oil"), "{blank}");
    let (ok, inside) = said(&["find", "art"]);
    assert!(ok && inside.contains("only inside longer words"), "{inside}");
    let (ok, hostile) = said(&["find", "\x1b]0;x"]);
    assert!(!ok && !hostile.contains("\x1b]0"), "{hostile:?}");
}

#[test]
fn many_files_are_counted_and_the_newest_are_named() {
    let files: Vec<(String, &[u8])> = (0..20).map(|n| (format!("n{n:02}.md"), &b"Oil.\n"[..])).collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(name, text)| (name.as_str(), *text)).collect();
    let found = town(&files).ssh("wren", &["find", "oil"], b"").out;
    assert!(found.contains("oil: 20 files") && found.contains("and 5 more: add a word"), "{found}");
    assert!(found.contains("n19.md") && !found.contains("n04.md"), "{found}");
}

#[test]
fn a_text_that_is_too_long_is_said_to_be_left() {
    let mut long = b"oil ".repeat((2 << 20) / 4);
    long.push(b'\n');
    let town = Town::with(|host| {
        host.searches = Some(ALLOWANCE);
        (host.room.file_bytes, host.room.total_bytes) = (4 << 20, 8 << 20);
    });
    let _ = town.ssh("wren", &["/oil.csv"], &long);
    let found = town.ssh("wren", &["find", "oil"], b"").out;
    assert!(found.contains("only by name, as they are over 2 MiB: oil.csv"), "{found}");
}

#[test]
fn a_server_without_searches_has_none_of_these() {
    let none = Town::new().ssh("wren", &["find", "oil"], b"");
    assert!(!none.ok() && none.err.contains("nothing is searched on this server"), "{}", none.err);
}
