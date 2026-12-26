//! What keys come to.

use ink_tui::{Did, Key, Tui, View};
use show::{Guy, Line, Page};

use crate::seat::Seat;

#[test]
fn a_page_is_shown_between_its_tabs_and_its_keys() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["about.md", "notes/"]));
    insta::assert_snapshot!("files", seat.see());
    let guy = Page::default().guy(Guy::Writing, ["hi, wren".into(), "all is live".into(), Line::default()]);
    seat.tui.go(0, View { page: guy, side: None, hints: Vec::new() });
    insta::assert_snapshot!("site", seat.see());
}

#[test]
fn only_what_changes_is_sent() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["about.md", "notes/"]));
    seat.see();
    seat.press(b"j");
    let moved = seat.tui.draw();
    assert!(!moved.contains("files") && moved.len() < 300, "{moved:?}");
    assert_eq!(seat.tui.draw(), "", "nothing changed");
    seat.screen.process(moved.as_bytes());
    let row = |text: &str| seat.screen.screen().contents().lines().find(|line| line.contains(text)).unwrap().to_owned();
    assert!(row("notes/").contains('\u{203a}') && !row("about.md").contains('\u{203a}'));
    seat.screen.process(Tui::close().as_bytes());
    assert_eq!(seat.screen.screen().contents(), "what was there");
}

#[test]
fn keys_move_or_come_to_something() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["a", "b", "c"]));
    assert_eq!(seat.press(b"\x1b[B\x1b[B\x1b[B"), [Did::Picked, Did::Picked, Did::Nothing]);
    assert_eq!(seat.tui.pick(), 2, "it stops at the last");
    assert_eq!(seat.press(b"\r"), [Did::Act(Key::Enter)]);
    assert_eq!(seat.press(b"dx"), [Did::Act(Key::Char('d')), Did::Nothing]);
    assert_eq!(seat.press(b"\x1b[C\x1b[D13"), [2, 0, 0, 2].map(Did::Tab));
    assert_eq!(seat.press(b"\x7f"), [Did::Up]);
    assert_eq!(seat.press(b"\x1b"), [Did::Up]);
    assert_eq!(seat.press(b"q\x03"), [Did::Leave, Did::Leave]);
    seat.tui.show(Seat::files(&["a"]));
    assert_eq!(seat.tui.pick(), 0, "a row that is gone is not picked");
}

#[test]
fn a_question_takes_the_keys_until_it_is_answered() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.tui.ask("its new name", "old");
    assert!(seat.see().contains("its new name \u{203a} old"));
    assert!(!seat.screen.screen().hide_cursor());
    assert_eq!(seat.press(b"q\x7f\x7f.md\r").last(), Some(&Did::Gave("ol.md".to_owned())));
    seat.see();
    assert!(seat.screen.screen().cursor_position().0 < 15, "back in the list");
    seat.tui.sure("delete a?");
    assert!(seat.see().contains("delete a?"));
    assert_eq!(seat.press(b"\ry"), [Did::Nothing, Did::Sure], "enter alone is no yes");
    seat.tui.sure("delete a?");
    assert_eq!(seat.press(b"\x1b"), [Did::Dropped]);
    seat.tui.say("done");
    assert!(seat.see().contains("done"));
    seat.press(b"j");
    assert!(!seat.see().contains("done"), "until the next key");
}
