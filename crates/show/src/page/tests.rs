use super::Space;
use crate::{Columns, Guy, Line, Page, Screen, Tone};

const WIDE: Space = Space { width: 80, few: false, blink: false };

#[test]
fn a_page_is_set_in_and_ends_in_one_blank_line() {
    let page = Page::default().line("hi").gap().rows(Columns::<1>(Vec::new())).rows(Columns([["a".into()]].into()));
    assert_eq!(page.gap().gap().draw(&Screen::plain()), "  hi\n\n  a\n\n");
}

#[test]
fn rows_under_a_line_are_set_in_further_than_it() {
    let page = Page::default().line("send").under(Columns([["a".into()]].into())).draw(&Screen::plain());
    assert_eq!(page, "  send\n    a\n\n");
    let guy = Page::default().guy(Guy::Glad, ["hi".into(), Line::default(), Line::default()]);
    let guy = guy.draw(&Screen::plain());
    assert!(guy.lines().all(|line| line.trim_end() == line), "{guy:?}");
}

#[test]
fn on_a_narrow_screen_what_a_row_says_goes_under_it() {
    let screen = Screen::new(false, 20);
    let rows = Columns::plain([["ssh there undo", "takes it back"], ["ls", ""]].map(|row| row.map(str::to_owned)));
    let page = Page::default().under(rows).draw(&screen);
    assert_eq!(page, "    ssh there undo\n      takes it back\n    ls\n\n");
    let says = ["your site is live".into(), Line::default(), "all is well".into()];
    assert_eq!(Page::default().guy(Guy::Glad, says).draw(&screen), "  your site is live\n  all is well\n\n");
}

#[test]
fn he_is_not_drawn_where_his_letters_are_missing() {
    let says = || ["hi".into(), Line::default(), Line::default()];
    let bare = Screen::plain().with_few();
    assert_eq!(Page::default().guy(Guy::Glad, says()).draw(&bare), "  hi\n\n");
    assert!(Page::default().guy(Guy::Glad, says()).draw(&Screen::plain()).contains('╭'));
}

#[test]
fn he_blinks_with_his_eyes_alone() {
    let page = Page::default().guy(Guy::Writing, ["hi".into(), Line::default(), Line::default()]);
    let (open, shut) = (page.set(WIDE), page.set(Space { blink: true, ..WIDE }));
    let changed: Vec<_> = open.iter().zip(&shut).filter(|(open, shut)| open != shut).collect();
    assert!(matches!(*changed, [_]), "{changed:?}");
}

#[test]
fn each_row_that_can_be_picked_has_a_number_and_all_its_lines_have_it() {
    let rows =
        |names: &[&str]| Columns(names.iter().map(|name| [Line::from((*name).to_owned()), "does".into()]).collect());
    let page = Page::default().line("head").picks(rows(&["a", "b"])).under(rows(&["no"])).picks(rows(&["c"]));
    let picks = |width| page.set(Space { width, ..WIDE }).into_iter().filter_map(|line| line.pick).collect::<Vec<_>>();
    assert_eq!((picks(80), picks(6)), (vec![0, 1, 2], vec![0, 0, 1, 1, 2, 2]));
}

#[test]
fn two_pages_go_next_to_each_other_where_there_is_room() {
    let one = |name: &'static str| Page::default().line(name).picks(Columns([["row".into()], ["row".into()]].into()));
    let page = Page::default().beside(one("left"), one("right").line("more"));
    let wide = page.draw(&Screen::new(false, 100));
    assert!(wide.starts_with(&format!("  left{:1$}right\n", "", 46)), "{wide}");
    assert_eq!(page.draw(&Screen::new(false, 80)).lines().count(), 10);
    let picks = |width| page.set(Space { width, ..WIDE }).iter().filter_map(|line| line.pick).max();
    assert_eq!(picks(80), Some(3), "each row has its own number");
}

#[test]
fn where_halves_are_too_narrow_the_left_one_has_what_the_right_one_leaves() {
    let page = Page::default().beside(Page::default().line("x".repeat(60)), Page::default().line("right"));
    let drawn = page.draw(&Screen::new(false, 100));
    assert!(drawn.contains(&("x".repeat(60) + &" ".repeat(33) + "right\n")), "{drawn}");
}

#[test]
fn tiles_go_two_and_two() {
    let page = Page::default().tiles(["a", "b", "c"].map(|name| Page::default().line(name)));
    let drawn = page.draw(&Screen::new(false, 100));
    assert_eq!(drawn.split_whitespace().collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(drawn.lines().filter(|line| !line.is_empty()).count(), 2, "{drawn}");
}

/// A list that would cut itself to any room is not taken to fit in half of it.
#[test]
fn two_pages_go_side_by_side_only_where_neither_loses_a_letter() {
    let name = "2026-06-05-a-walk-by-the-lake-and-back-again.md";
    let left = Page::default().listed(Columns(vec![[Line::from("just now"), name.into()]]));
    let right = Page::default().line("rsync -r ./blog/ localhost:/ sends all of it");
    let page = Page::default().beside(left, right);
    let drawn = |width| {
        let lines = page.set(Space { width, few: false, blink: false });
        (lines.len(), lines.iter().map(|line| line.draw(&Screen::plain())).collect::<String>())
    };
    for width in [90, 100, 120] {
        let (_, text) = drawn(width);
        assert!(text.contains(name), "{width}: {text}");
    }
    assert!(drawn(90).0 > drawn(120).0, "under each other, then side by side");
}

#[test]
fn a_long_line_breaks_between_words_where_the_width_is_known_and_what_is_typed_stays_whole() {
    let site: model::Address = "https://wren.test".parse().unwrap();
    let line = Line::from(Tone::Ink.say("stats")).and("  ").and("three words more");
    let line = line.and(Tone::Quiet.say(" at ")).and(Tone::Ink.say("wren.test").to(site.at(&model::Route::home())));
    let page = Page::default().line(line).line(Tone::Strong.say("ssh wren.test a long command to copy"));
    let drawn = |screen: Screen| anstream::adapter::strip_str(&page.draw(&screen)).to_string();
    let typed = "  ssh wren.test a long command to copy\n\n";
    assert_eq!(drawn(Screen::new(true, 20)), "  stats  three words\n  more at wren.test\n".to_owned() + typed);
    assert_eq!(drawn(Screen::wide(true)), "  stats  three words more at wren.test\n".to_owned() + typed);
    let row = Page::default().under(Columns([["undo".into(), "takes the last one back".into()]].into()));
    assert_eq!(row.draw(&Screen::new(false, 20)), "    undo\n      takes the last\n      one back\n\n");
}
