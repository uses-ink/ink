use super::Line;
use crate::{Screen, Tone};

#[test]
fn a_line_with_a_shorter_form_says_that_before_any_of_it_is_cut() {
    let line = Line::from("one.md  two.md  three.md")
        .or(Line::from("one.md  two.md  and 1 more"))
        .or(Line::from("one.md  and 2 more"));
    let drawn = |most| line.cut(most).draw(&Screen::plain());
    assert_eq!(drawn(30), "one.md  two.md  three.md");
    assert_eq!(drawn(18), "one.md  and 2 more");
    assert_eq!(drawn(11), "one.m\u{2026} more");
}

#[test]
fn a_name_is_cut_and_not_what_is_counted_after_it() {
    let line = Line::from("a-long-name.md").and(Tone::Quiet.say("  and 2 more").whole());
    assert_eq!(line.cut(20).draw(&Screen::plain()), "a-l\u{2026}e.md  and 2 more");
    assert_eq!(line.cut(8).width(), 8);
}

#[test]
fn a_joined_emoji_is_kept_or_left_out_whole() {
    let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
    let line = Line::from(format!("{family}{family}{family}{family}{family}.md"));
    for most in 4..line.width() {
        let cut = line.cut(most);
        assert!(cut.width() <= most, "{most}: {}", cut.width());
        let text = cut.draw(&Screen::plain()).replace(family, "");
        assert!(!text.chars().any(|letter| ('\u{1f466}'..='\u{1f469}').contains(&letter)), "{most}: {text:?}");
    }
}

#[test]
fn a_link_takes_no_room_and_is_only_there_with_colour() {
    let site: model::Address = "https://wren.test".parse().unwrap();
    let line = Line::from(Tone::Ink.say("gears").to(site.at(&"/gears/".parse().unwrap()))).and("!");
    let drawn = line.draw(&Screen::new(true, 80));
    assert!(drawn.contains("\u{1b}]8;;https://wren.test/gears/\u{1b}\\"), "{drawn:?}");
    assert!(drawn.ends_with("\u{1b}]8;;\u{1b}\\!"), "it ends where the words do: {drawn:?}");
    assert_eq!(anstream::adapter::strip_str(&drawn).to_string(), "gears!");
    assert_eq!((line.width(), line.draw(&Screen::plain())), (6, "gears!".to_owned()));
}
