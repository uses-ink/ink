//! A page and what belongs to its picked row.

use ink_tui::{Did, Key};
use show::Page;

use crate::seat::Seat;

#[test]
fn what_belongs_to_the_picked_row_is_beside_the_page_where_there_is_room() {
    let mut seat = Seat::new((100, 20));
    seat.tui.go(1, Seat::pair());
    insta::assert_snapshot!("beside", seat.see());
    assert!(seat.see().contains("space read on"));
    seat.press(b" ");
    let seen = seat.see();
    assert!(seen.contains("line 20") && seen.contains("about.md  1 kB"), "a leaf turns with the list in place: {seen}");
    seat.tui.enter();
    seat.press(b"\x1b[H\x1b[B\x1b[B");
    let seen = seat.see();
    assert!(!seen.contains("line 0\n") && seen.contains("line 1") && seen.contains("q back"), "{seen}");
    assert_eq!((seat.tui.pick(), seat.press(b"\x1b").as_slice()), (0, &[Did::Nothing][..]));
    assert_eq!(seat.press(b"j"), [Did::Picked], "back in the list");
}

#[test]
fn a_sign_drawn_in_its_parts_leaves_what_is_after_it() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["xx walk by the lake.md"]));
    seat.see();
    seat.tui.go(1, Seat::files(&["\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466} walk by the lake.md"]));
    let seen = seat.see();
    assert!(seen.contains("walk by the lake.md  1 kB"), "{seen}");
}

#[test]
fn on_a_narrow_screen_one_goes_in_and_comes_back() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::pair());
    assert!(!seat.see().contains("line 1"));
    seat.tui.enter();
    let seen = seat.see();
    assert!(seen.contains("line 1") && !seen.contains("notes/"), "{seen}");
    seat.press(b"\x7f");
    assert!(seat.see().contains("notes/"));
}

#[test]
fn what_is_looked_for_is_told_with_each_letter() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["a", "b"]));
    seat.tui.find();
    assert_eq!(seat.press(b"no"), ["n", "no"].map(|text| Did::Find(text.to_owned())));
    seat.tui.show(Seat::files(&["notes", "now"]));
    assert!(seat.see().contains("find \u{203a} no"), "it goes on");
    assert_eq!(seat.press(b"\x1b[B\r"), [Did::Picked, Did::Nothing]);
    assert_eq!(seat.press(b"d"), [Did::Act(Key::Char('d'))], "a letter is a key again");
    seat.tui.find();
    assert_eq!(seat.press(b"\x1b"), [Did::Find(String::new())]);
}

#[test]
fn all_that_can_be_pressed_can_be_clicked() {
    let mut seat = Seat::new((100, 20));
    seat.tui.go(1, Seat::pair());
    seat.see();
    // Columns and rows as a terminal counts them, from one.
    let click = |x: u16, y: u16| format!("\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m").into_bytes();
    assert_eq!(seat.press(&click(4, 1)), [Did::Tab(0)]);
    assert_eq!(seat.press(&click(4, 2)), [Did::Tab(0)], "the line under it too");
    assert_eq!(seat.press(&click(10, 6)), [Did::Picked]);
    assert_eq!(seat.tui.pick(), 1);
    assert_eq!(seat.press(&click(10, 6)), [Did::Act(Key::Enter)], "a second click goes in");
    assert_eq!(seat.press(&click(17, 20)), [Did::Act(Key::Char('d'))], "a hint is its key");
    assert_eq!(seat.press(&click(1, 15)), [Did::Nothing], "nothing is there");
    assert_eq!(seat.press(b"\x1b[<65;80;10M"), [Did::Nothing]);
    let seen = seat.see();
    assert!(!seen.contains("line 1\n") && seen.contains("line 3"), "the wheel turns what it is over: {seen}");
    assert_eq!(seat.press(b"\x1b[<64;5;10M"), [Did::Picked]);
    seat.press(&click(80, 10));
    assert!(seat.see().contains("q back"), "a click goes into a pane");
    seat.press(b"\x1b[<65;5;10M");
    assert!(!seat.see().contains("q back"), "and the wheel over the list comes back out");
    seat.tui.sure("delete it?");
    seat.see();
    assert_eq!(seat.press(&click(4, 1)), [Did::Nothing], "a question comes first");
    let picked = seat.tui.pick();
    assert_eq!(seat.press(b"\x1b[<65;5;10M\x1b[<64;5;10M"), [Did::Nothing, Did::Nothing]);
    assert_eq!(seat.tui.pick(), picked, "what is asked about stays picked");
    assert_eq!(seat.press(&click(3, 20)), [Did::Sure]);
    seat.tui.show(Seat::pair());
    assert_eq!(seat.press(&click(10, 6)), [Did::Nothing], "nothing of it was seen yet");
}

#[test]
fn what_is_shown_alone_has_the_whole_width() {
    let line = "scp -p uses.ink:/a/name/long/enough/to/break/in/a/half/of/a/screen.md .";
    let mut seat = Seat::new((100, 16));
    seat.tui.go(1, Seat::pair());
    seat.tui.beside(Some(Page::default().line(line)), Vec::new());
    seat.tui.enter();
    seat.tui.alone();
    let screen = seat.see();
    assert!(screen.contains(line), "{screen}");
}
