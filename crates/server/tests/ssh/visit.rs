//! What a writer sees and presses who types `ssh` and no command.

use std::time::Duration;

#[path = "visit/elsewhere.rs"]
mod elsewhere;
#[path = "visit/lines.rs"]
mod lines;
#[path = "visit/quiet.rs"]
mod quiet;

use crate::seat::Seat;
use crate::town::Town;

pub fn town() -> Town {
    let town = Town::with(|host| host.worker.clock = || jiff::Timestamp::UNIX_EPOCH);
    for (name, text) in [("hi.md", "# Hi\n\nFrom a pipe.\n"), ("/notes/a.md", "One.\n")] {
        assert!(town.ssh("wren", &[name], text.as_bytes()).ok());
    }
    town
}

#[test]
fn a_writer_looks_around_and_leaves() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    insta::assert_snapshot!("visit-site", seat.see("wren.localhost/ is live"));
    seat.press("\x1b[C");
    insta::assert_snapshot!("visit-files", seat.see("all you sent"));
    seat.press("\r").see("From a pipe.");
    seat.press("\x7f").see("all you sent");
    seat.press("j\r").see("a.md");
    for (key, says) in [
        ("3", "nobody has opened"),
        ("4", "what changed"),
        ("5", "the computers that may come in"),
        ("6", "you have given all of yours"),
        ("?", "shift and drag"),
        ("\x1b", "you have given all of yours"),
    ] {
        seat.press(key).see(says);
    }
    // With caps lock on, too.
    seat.press("Q").see("bye!");
    assert!(seat.done());
}

#[test]
fn a_file_is_renamed_and_deleted_and_comes_back() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2").see("all you sent");
    seat.press("r").see("its new name");
    // The name it has: nothing is done, and nothing is said to be wrong.
    seat.press("\r").see("enter open");
    seat.press("r").see("its new name");
    seat.press("\x15hello.md\r").see("hello.md  page  /hello/");
    let renamed = seat.see("hi.md is hello.md now  http://wren.localhost/hello/");
    // How long that took was asked by nobody.
    assert!(!renamed.contains("/hello/ in "), "{renamed}");
    assert!(town.has("wren", "/hello/") && !town.has("wren", "/hi/"));
    seat.press("d").see("delete hello.md?");
    seat.press("n").see("enter open");
    assert!(town.has("wren", "/hello/"), "no is no");
    seat.press("dy").see("hello.md is deleted: undo it on history");
    assert!(!town.has("wren", "/hello/"));
    seat.press("4").see("- hello.md");
    seat.press("u").see("take back the last change?");
    seat.press("y").see("the last change is taken back");
    assert!(town.has("wren", "/hello/"));
    seat.press("2r\x15../../notes/a.md\r").see("notes/a.md is already there");
    seat.press("\x15zebra.html\r").see("hello.md is zebra.html now, and is not on your site");
    // The mark went down with it, past the folder.
    seat.press("d").see("delete zebra.html?");
}

#[test]
fn what_changed_since_it_was_shown_is_not_touched() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("4").see("notes");
    seat.press("u").see("take back the last change?");
    assert!(town.ssh("wren", &["later.md"], b"Later.\n").ok());
    seat.press("y").see("it changed in the meantime");
    assert!(town.has("wren", "/later/"));
    seat.press("2").see("later.md");
    seat.press("d").see("delete hi.md?");
    assert!(town.ssh("wren", &["hi.md"], b"Another, and longer.\n").ok());
    seat.press("y").see("it changed in the meantime");
    assert!(town.has("wren", "/hi/"));
}

#[test]
fn a_file_is_found_by_a_part_of_its_name_and_opened_with_the_mouse() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("is live");
    // The second tab, then the row of what is found.
    seat.press("\x1b[<0;12;1M").see("all you sent");
    seat.press("/a.m").see("notes/a.md");
    seat.press("\r").see("esc back");
    seat.press("\x1b[<0;8;5M").see("One.");
    seat.press("\x1b").see("called a.m");
    seat.press("\x1b").see("all you sent");
}

#[test]
fn a_note_is_under_its_line_whatever_ends_the_lines_above() {
    let town = Town::new();
    assert!(town.ssh("wren", &["cr.md"], "\u{feff}one\r\rSee [it](gone.md).\r".as_bytes()).ok());
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("to fix");
    seat.press("\r").see("\u{2570} gone.md is not in the folder");
}

#[test]
fn what_is_sent_meanwhile_is_seen_at_once() {
    let town = Town::new();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("nothing is in it yet");
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    seat.see("wren.localhost/ is live");
    seat.press("2").see("hi.md");
    seat.press("r").see("its new name");
    assert!(town.ssh("wren", &["new.md"], b"New.\n").ok());
    let asked = seat.see("its new name");
    assert!(!asked.contains("new.md"), "nothing moves under a question: {asked}");
    seat.press("\x1b").see("new.md");
}

#[test]
fn a_file_is_left_before_the_visit_is() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("2\r").see("q back");
    seat.press("q").see("q leave");
    seat.press("q").see("bye!");
    assert!(seat.done());
}

#[test]
fn a_computer_is_named_and_the_only_one_stays_in() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.press("5").see("computer-1");
    seat.press("r\x15Laptop\r").see("computer-1 is laptop now");
    // A key that could only be refused is not told, and does nothing.
    let seen = seat.press("d").see("r rename");
    assert!(!seen.contains("d remove"), "{seen}");
    let adding = seat.press("a").see("the code it shows");
    assert!(adding.contains("for an app or a job, leave and type"), "{adding}");
    seat.press("nonsense\r").see("the code the other computer shows is");
    // Never mind leads back to the list, not into what was beside the question.
    seat.press("\x1b").see("q leave");
    seat.press("a").see("the code it shows");
    seat.press("\x15ssh localhost keys add tidy-otter\r").see("no computer waits for you");
    seat.press("\x03").see("bye!");
    assert!(seat.done());
    assert!(town.ssh("wren", &["keys"], b"").out.contains("laptop"));
}

#[test]
fn whoever_stays_is_sent_home_when_the_server_stops_or_nothing_is_pressed() {
    let town = town();
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("is live");
    town.stop.cancel();
    seat.see("ink is stopping for a moment");
    assert!(seat.done());
    let town = Town::with(|host| host.pace.idle = Duration::from_millis(500));
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("this closes soon: any key keeps it open");
    seat.see("you were away for a while");
    assert!(seat.done());
}

#[test]
fn the_key_that_keeps_a_visit_open_does_nothing_else() {
    let town = Town::with(|host| host.pace.idle = Duration::from_secs(2));
    let mut seat = Seat::new(&town, "wren", "xterm-256color");
    seat.see("this closes soon: any key keeps it open");
    seat.press("q").press("2").see("files  nothing is in it yet");
    seat.see("this closes soon: any key keeps it open");
}

#[test]
fn a_terminal_that_can_do_little_is_told_how_the_site_stands() {
    let town = town();
    for term in ["dumb", "linux"] {
        let mut seat = Seat::new(&town, "wren", term);
        let seen = seat.see("all you can do");
        assert!(seen.contains("is live") && !seen.contains("look around"), "{seen}");
        assert!(seat.done());
    }
}
