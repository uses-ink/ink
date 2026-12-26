//! How a page goes on a screen.

use ink_tui::{Tui, View};
use show::{Columns, Line, Page, Tone};

use crate::seat::Seat;

#[test]
fn a_page_longer_than_the_screen_moves_with_what_is_picked() {
    let mut seat = Seat::new((40, 14));
    let names: Vec<String> = (0..30).map(|nth| format!("post-{nth}.md")).collect();
    seat.tui.go(1, Seat::files(&names.iter().map(String::as_str).collect::<Vec<_>>()));
    assert!(!seat.see().contains("post-20.md"));
    seat.press(b"\x1b[F");
    let seen = seat.see();
    assert!(seen.contains("\u{203a} post-29.md") && seen.contains("31 of 31"), "{seen}");
    seat.press(b"\x1b[H");
    let seen = seat.see();
    assert!(seen.lines().any(|line| line.trim_end() == "  files"), "with its head:\n{seen}");
}

#[test]
fn it_goes_on_the_smallest_screen_and_on_any_after() {
    let mut seat = Seat::new(Tui::LEAST);
    seat.tui.go(1, Seat::files(&["about.md"]));
    assert!(seat.see().contains("about.md"));
    for size in [(1, 1), (0, 0), (200, 3), (3, 200), (u16::MAX, u16::MAX), (80, 24)] {
        seat.tui.resize(size);
        seat.tui.ask("what", "a long answer");
        seat.tui.draw();
        seat.tui.show(Seat::files(&["about.md"]));
        seat.tui.draw();
    }
}

#[test]
fn a_long_line_goes_on_under_itself_and_is_one_row_still() {
    let mut seat = Seat::new((34, 16));
    let long = "a paragraph as writers send them, all of it on one line";
    let rows = vec![[Line::from(long)], [Tone::Note.say("x".repeat(40)).into()]];
    let page = Page::default().drawn("\u{1b}[31mred words that go on for longer than there is room\u{1b}[0m");
    seat.tui.go(1, View { page: page.picks(Columns(rows)), side: None, hints: Vec::new() });
    insta::assert_snapshot!("long", seat.see());
    seat.press(b"j");
    assert_eq!((seat.tui.pick(), seat.see().matches('\u{203a}').count()), (1, 1));
}

#[test]
fn the_tab_that_is_shown_is_not_dim() {
    let mut seat = Seat::new((60, 16));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.see();
    let dim = |x, y| seat.screen.screen().cell(y, x).unwrap().dim();
    assert!(!dim(11, 0) && !dim(11, 1) && dim(3, 0) && dim(3, 1));
}

#[test]
fn a_link_can_be_clicked_and_ends_where_it_does() {
    let mut seat = Seat::new((60, 16));
    let page = |to: &str| {
        let site: model::Address = to.parse().unwrap();
        let link = Tone::Ink.say("my site").to(site.at(&model::Route::home()));
        View { page: Page::default().line(Line::from("see ").and(link).and(" there")), side: None, hints: Vec::new() }
    };
    seat.tui.go(0, page("https://a.test"));
    let drawn = seat.tui.draw();
    assert_eq!(drawn.matches("\u{1b}]8;;https://a.test/").count(), 1, "{drawn:?}");
    assert!(drawn.contains("\u{1b}]8;;\u{1b}\\"), "{drawn:?}");
    assert_eq!(seat.tui.draw(), "");
    seat.tui.show(page("https://b.test"));
    assert!(seat.tui.draw().contains("https://b.test/"), "the same words lead elsewhere");
}

#[test]
fn a_row_taller_than_the_screen_is_seen_from_its_start() {
    let mut seat = Seat::new((34, 12));
    let rows = vec![[Line::from("start ".to_owned() + &"word ".repeat(80))], ["next".into()]];
    seat.tui.go(1, View { page: Page::default().line("head").picks(Columns(rows)), side: None, hints: Vec::new() });
    assert!(seat.see().contains("\u{203a} start"));
}

#[test]
fn an_answer_in_wide_letters_is_seen_to_its_end() {
    let mut seat = Seat::new((34, 12));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.tui.ask("name", &("\u{4e16}".repeat(30) + "end"));
    assert!(seat.see().contains("\u{4e16}end"));
}

#[test]
fn without_colour_no_letter_is_faint() {
    let mut tui = Tui::new(vec!["site"], (60, 16), false);
    tui.go(0, Seat::files(&["about.md"]));
    let drawn = tui.draw();
    assert!(drawn.contains("about.md") && drawn.contains("\u{1b}[1m"), "{drawn:?}");
    assert!(!drawn.contains("\u{1b}[2m"), "{drawn:?}");
}

#[test]
fn the_cursor_is_seen_on_the_picked_row_and_where_an_answer_is_wanted() {
    let mut seat = Seat::new((40, 14));
    let cursor = |seat: &mut Seat| {
        let seen = seat.see();
        assert!(!seat.screen.screen().hide_cursor(), "{seen}");
        let (row, _) = seat.screen.screen().cursor_position();
        seen.lines().nth(row.into()).unwrap_or_default().to_owned()
    };
    seat.tui.go(1, Seat::files(&["about.md", "hi.md"]));
    assert!(cursor(&mut seat).contains("\u{203a} about.md"));
    seat.press(b"j");
    assert!(cursor(&mut seat).contains("\u{203a} hi.md"));
    seat.tui.sure("delete hi.md?");
    assert!(cursor(&mut seat).contains("delete hi.md?"));
    seat.press(b"n");
    seat.tui.say("this closes soon");
    seat.tui.ask("its new name", "hi.md");
    let asked = cursor(&mut seat);
    assert!(asked.contains("its new name") && seat.see().contains("this closes soon"), "{asked}");
}
