//! The same page at the sizes of a phone, a small window and a wide screen.

use ink_tui::{Did, Hint, Key, Tui, View};
use show::{Columns, Line, Page, Tone};

use crate::seat::Seat;

/// As many keys as the files of a writer have, and a row too long for a small screen.
fn files() -> View {
    let rows =
        [("about.md", "page", "/about/"), ("notes/a-rather-long-name-of-a-post.md", "post", "/notes/a-rather-long/")];
    let rows = rows.map(|(name, kind, at)| [Line::from(name), Tone::Quiet.say(kind).into(), Line::from(at)]);
    let text = (0..40).fold(Page::default().line("about.md"), |page, nth| page.line(format!("line {nth} of it")));
    let hint = |key, shown, does| Hint { key, shown, does };
    View {
        page: Page::default().line(Tone::Ink.say("files")).picks(Columns(rows.into())),
        side: Some(text),
        hints: vec![
            hint(Key::Enter, "enter", "open"),
            hint(Key::Char('r'), "r", "rename"),
            hint(Key::Char('d'), "d", "delete"),
            hint(Key::Char('/'), "/", "find"),
            hint(Key::Char('c'), "c", "copy"),
        ],
    }
}

fn seen(size: (u16, u16)) -> String {
    let mut seat = Seat::new(size);
    seat.tui.go(1, files());
    seat.see()
}

#[test]
fn a_key_that_does_not_fit_on_the_one_line_is_told_by_the_list_of_keys() {
    for (name, size) in [("80x24", (80, 24)), ("60x20", (60, 20)), ("40x20", (40, 20)), ("200x60", (200, 60))] {
        let screen = seen(size);
        assert!(screen.contains("enter open") && screen.contains("? keys"), "{name}:\n{screen}");
        assert_eq!(screen.contains("q leave"), size.0 >= 60, "{name}:\n{screen}");
        insta::assert_snapshot!(name, screen);
        let mut seat = Seat::new(size);
        seat.tui.go(1, files());
        seat.press(b"?");
        let mut keys = seat.see();
        // As far as the list goes.
        for _ in 0..4 {
            seat.press(b" ");
            keys.push_str(&seat.see());
        }
        for does in ["rename", "delete", "find", "copy", "leave"] {
            assert!(keys.contains(does), "{does} at {name}:\n{keys}");
        }
    }
}

#[test]
fn where_the_tabs_do_not_fit_those_before_and_after_are_a_click_away() {
    let mut seat = Seat::new((34, 16));
    let tabs = vec!["site", "files", "stats", "history", "keys", "invites"];
    seat.tui = Tui::new(tabs, (34, 16), true);
    seat.tui.go(3, Seat::files(&["a"]));
    let screen = seat.see();
    let head = screen.lines().next().unwrap_or_default();
    assert!(["\u{2039}", "stats", "history", "\u{203a}"].iter().all(|shown| head.contains(shown)), "{screen}");
    assert!(!head.contains("files"), "{screen}");
    assert_eq!(seat.press(b"\x1b[<0;3;1M"), [Did::Tab(1)]);
    let after = head.chars().position(|sign| sign == '\u{203a}').unwrap_or_default() + 1;
    let next = seat.press(format!("\x1b[<0;{after};1M").as_bytes());
    assert!(matches!(next[..], [Did::Tab(4 | 5)]), "{next:?} {screen}");
}

#[test]
fn a_long_row_breaks_by_itself_and_is_marked_once() {
    let mut seat = Seat::new((40, 20));
    seat.tui.go(1, files());
    seat.press(b"j");
    let screen = seat.see();
    assert_eq!(screen.matches('\u{203a}').count(), 1, "{screen}");
    assert!(screen.lines().any(|line| line.contains("about.md  page  /about/")), "{screen}");
}

#[test]
fn a_question_and_what_came_of_it_are_whole_on_a_narrow_screen() {
    let mut seat = Seat::new((34, 20));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.tui.say("a-rather-long-name-of-a-post.md is deleted: undo it on history");
    assert!(seat.see().contains("history"));
    seat.tui.ask("the code the other computer shows is 2 words", "tidy-otter");
    let screen = seat.see();
    assert!(screen.contains("2 words") && screen.contains("\u{203a} tidy-otter"), "{screen}");
}

#[test]
fn a_text_is_searched_where_it_is_read() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, files());
    seat.tui.enter();
    seat.see();
    seat.press(b"/LINE 3");
    let screen = seat.see();
    assert!(
        screen.contains("search \u{203a} LINE 3") || screen.contains("search  1 of 11 \u{203a} LINE 3"),
        "{screen}"
    );
    assert!(screen.contains("line 3 of it"), "{screen}");
    seat.press(b"\r");
    seat.press(b"nn");
    let screen = seat.see();
    assert!(screen.contains("line 31 of it") && screen.contains("n next"), "{screen}");
    seat.press(b"N");
    assert!(seat.see().contains("line 30 of it"));
    seat.press(b"\x1b");
    let screen = seat.see();
    assert!(screen.contains("q back") && !screen.contains("n next"), "esc ends the search and no more: {screen}");
}

#[test]
fn a_screen_is_turned_and_both_ends_are_a_key_away() {
    let mut seat = Seat::new((40, 14));
    let names: Vec<String> = (0..30).map(|nth| format!("post-{nth}.md")).collect();
    let mut view = Seat::files(&names.iter().map(String::as_str).collect::<Vec<_>>());
    view.page = view.page.line("after the list");
    seat.tui.go(1, view);
    seat.see();
    assert_eq!(seat.press(b"\x1b[6~"), [Did::Picked]);
    assert!(seat.tui.pick() > 1);
    seat.press(b"G");
    let screen = seat.see();
    assert!(screen.contains("post-29.md") && screen.contains("after the list"), "{screen}");
    seat.press(b"g");
    assert_eq!(seat.tui.pick(), 0);
    // Past the last row, what is under the list comes into sight.
    seat.press(&b"j".repeat(31));
    assert!(seat.see().contains("after the list"));
    seat.press(&b"k".repeat(60));
    assert!(seat.see().lines().any(|line| line.trim() == "files"));
}

#[test]
fn every_key_is_listed_and_any_key_puts_the_list_away() {
    let mut seat = Seat::new((60, 24));
    seat.tui.go(1, files());
    seat.press(b"?");
    let screen = seat.see();
    insta::assert_snapshot!("keys", screen);
    assert_eq!(seat.press(b"d"), [Did::Nothing], "it does nothing else");
    assert!(seat.see().contains("about.md"));
}

#[test]
fn one_made_too_small_says_so() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.see();
    seat.tui.resize((30, 8));
    assert!(seat.see().contains("too small"));
    assert_eq!(seat.press(b"q"), [Did::Leave]);
}

#[test]
fn what_is_set_in_goes_on_under_itself() {
    let mut seat = Seat::new((34, 16));
    let page = Page::default().line("    a note that is too long for one line");
    seat.tui.go(1, View { page, side: None, hints: Vec::new() });
    let screen = seat.see();
    let set_in =
        screen.lines().filter(|line| line.starts_with("      ") && !line.contains("keys") && !line.trim().is_empty());
    assert_eq!(set_in.count(), 2, "{screen}");
}

#[test]
fn a_first_row_that_does_not_fit_whole_leaves_the_head_of_the_page_in_sight() {
    let mut seat = Seat::new((40, 12));
    let long = "a long name that goes on ".repeat(6);
    let head = (0..5).fold(Page::default().line("the site is live"), |page, _| page.line("more"));
    let rows = Columns(vec![[Line::from(long)]]);
    seat.tui.go(1, View { page: head.picks(rows), side: None, hints: Vec::new() });
    assert!(seat.see().contains("the site is live"), "{}", seat.see());
}
