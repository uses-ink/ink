//! What a visit says there is to fix, and what became of each file.

use crate::seat::Seat;
use crate::town::Town;

fn town() -> Town {
    let town = Town::new();
    // No key: its body is a sentence that says so.
    let key = "-----BEGIN OPENSSH PRIVATE KEY-----\nVGhpcyBpcyBubyBrZXkuIEl0IGlzIG1hZGUgdXAsIGZvciBhIHRlc3Qgb2YgaW5rLg==\n-----END OPENSSH PRIVATE KEY-----\n";
    let broken = "---\ntitle: Broken\n---\nOne.\n\nSee [the other](gone.md).\n";
    for (name, text) in [("gears.md", "Gears.\n"), ("broken.md", broken), ("/id_ed25519", key)] {
        town.ssh("wren", &[name], text.as_bytes());
    }
    town
}

#[test]
fn the_first_tab_has_what_to_fix_and_enter_opens_the_file_there() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    let front = seat.see("2 things");
    assert!(
        front.contains("\u{203a} id_ed25519   there is a private key in this") && front.contains("broken.md:6"),
        "{front}"
    );
    // A key that got out comes first.
    seat.press("\r").see("a private key is not shown here");
    seat.press("qj").see("broken.md:6");
    let opened = seat.press("\r").see("q back");
    assert!(opened.contains("6  See [the other](gone.md)."), "{opened}");
    assert!(opened.contains("gone.md is not in the folder"), "{opened}");
    seat.press("qc").see("asked your terminal to copy http://wren.localhost/");
}

#[test]
fn the_files_tab_says_what_became_of_each_and_copies_its_address() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    insta::assert_snapshot!("fates", seat.see("private key"));
    seat.press("c").see("asked your terminal to copy http://wren.localhost/broken/");
    seat.press("G");
    // It has no address, so none is offered.
    let seen = seat.see("\u{203a} id_ed25519");
    assert!(seen.contains("r rename") && !seen.contains("copy link"), "{seen}");
    seat.press("/nothing").see("esc shows all of them");
}

#[test]
fn an_empty_folder_says_how_to_fill_it() {
    let town = Town::new();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("say hello");
    seat.press("4").see("send a file: each change shows here");
    seat.press("3").see("send someone your address: http://wren.localhost/");
}

#[test]
fn tabs_are_blanks_and_a_search_says_how_far_it_looked() {
    let town = Town::new();
    let long = format!("```\n\tindented\n```\n{}LASTWORD\n", "more of it\n\n".repeat(6000));
    town.ssh("wren", &["long.md"], long.as_bytes());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    let opened = seat.press("\r").see("q back");
    assert!(opened.contains("    indented") && !opened.contains("u{9}"), "{opened}");
    seat.press("/lastword").see("not in the first 64 KiB");
}

#[test]
fn settings_that_do_not_parse_are_a_row_to_open_and_the_rest_keeps_its_address() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("/gears/");
    town.ssh("wren", &["_ink.toml"], b"look = [\n");
    // What was told before stands beside what is in the way.
    let files = seat.see("_ink.toml");
    assert!(files.contains("/gears/"), "{files}");
    seat.press("1").see("as it was");
    let front = seat.see("it does not parse");
    assert!(front.contains("\u{203a}"), "{front}");
    seat.press("j").press("\r").see("look = [");
}

/// One sends, is refused, and only then looks: the site is what it was, and so is what is told of it.
#[test]
fn a_visit_opened_after_a_refusal_knows_what_the_site_still_is() {
    let town = town();
    town.ssh("wren", &["_ink.toml"], b"look = [\n");
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    let front = seat.see("as it was");
    let front = if front.contains("to fix") { front } else { seat.see("to fix") };
    assert!(front.contains("id_ed25519") && front.contains("private key"), "{front}");
    let files = seat.press("2").see("/gears/");
    assert!(files.contains("private key") && files.contains("post") || files.contains("page"), "{files}");
}
