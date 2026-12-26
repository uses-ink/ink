//! Looking for letters in a long text, and what a list costs.

use ink_tui::{Did, Key, View};
use show::Page;
use vt100::Parser;

use crate::seat::Seat;

/// A long page of one line and then many, with the search begun.
fn searching(size: (u16, u16), first: &str, typed: &str) -> Seat {
    let mut seat = Seat::new(size);
    let page = (0..40).fold(Page::default().line(first.to_owned()), |page, nth| page.line(format!("line {nth}")));
    seat.tui.go(1, View { page, side: None, hints: Vec::new() });
    seat.see();
    seat.press(format!("/{typed}").as_bytes());
    seat
}

/// The letters that are turned around.
fn lit(screen: &Parser) -> String {
    let screen = screen.screen();
    let (rows, columns) = screen.size();
    let cells = (0..rows.get()).flat_map(|row| (0..columns.get()).filter_map(move |column| screen.cell(row, column)));
    cells.filter(|cell| cell.inverse()).map(vt100::Cell::contents).collect()
}

#[test]
fn what_goes_over_the_end_of_a_row_is_found() {
    let mut seat = searching((34, 16), "these are a great many words purple and grey", "words purple");
    let screen = seat.see();
    assert!(screen.contains("1 of 1"), "{screen}");
    assert_eq!(lit(&seat.screen).replace(' ', ""), "wordspurple", "{screen}");
}

#[test]
fn what_is_after_a_sign_of_many_letters_is_lit_where_it_is() {
    let mut seat =
        searching((60, 16), "the family \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} then NEEDLE after it", "needle");
    seat.see();
    assert_eq!(lit(&seat.screen), "NEEDLE");
}

#[test]
fn no_other_key_takes_a_search_away() {
    let mut seat = searching((80, 24), "needle", "need");
    assert_eq!(seat.press(b"\t"), [Did::Nothing]);
    seat.press(b"le");
    assert!(seat.see().contains("needle"));
    assert_eq!(lit(&seat.screen), "needle");
}

#[test]
fn what_was_found_is_still_seen_on_a_screen_of_another_size() {
    let mut seat = searching((80, 16), "needle", "line 30");
    seat.press(b"\r");
    seat.tui.resize((34, 12));
    seat.screen = Seat::terminal((34, 12));
    let screen = seat.see();
    assert!(screen.contains("line 30"), "{screen}");
}

#[test]
fn on_a_screen_too_small_q_leaves_and_nothing_else_is_taken() {
    let mut seat = searching((80, 24), "needle", "");
    seat.tui.resize((20, 8));
    seat.screen = Seat::terminal((20, 8));
    assert!(seat.see().contains("too small\nq leaves"), "{}", seat.screen.screen().contents());
    assert_eq!(seat.press(b"xq"), [Did::Nothing, Did::Leave]);
}

#[test]
fn what_the_keys_are_says_that_there_is_more_and_space_reads_on() {
    let mut seat = Seat::new((40, 12));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.see();
    seat.press(b"?");
    let first = seat.see();
    assert!(first.contains(" of "), "{first}");
    seat.press(b" ");
    let next = seat.see();
    // A screen on, and not one line.
    let shown = |screen: &str| screen.lines().skip(3).take(5).map(str::to_owned).collect::<Vec<_>>();
    assert!(shown(&next).iter().all(|line| line.trim().is_empty() || !shown(&first).contains(line)), "{first}\n{next}");
}

/// A test may take five seconds: laying out all of it for every key would take these many times that.
#[test]
fn a_key_in_a_list_of_thousands_costs_next_to_nothing() {
    let names: Vec<String> = (0..3000).map(|nth| format!("2026-05-05-post-{nth}.md")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut seat = Seat::new((80, 24));
    seat.tui.go(1, Seat::files(&names));
    seat.see();
    for _ in 0..200 {
        seat.tui.press(Key::Down);
        seat.tui.draw();
    }
    assert_eq!(seat.tui.pick(), 200);
}
