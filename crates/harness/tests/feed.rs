//! A feed stays small however long a writer has been at it.

#![cfg(test)]

use ink_harness::Case;

#[test]
fn a_feed_has_the_newest_posts_only() {
    let days = (1..=31).map(|day| (format!("2026-10-{day:02}-day-{day}.md"), format!("# Day {day}\n\nx\n")));
    let case = days.fold(Case::new("a long feed"), |case, (name, text)| case.file(&name, &text));
    let titles: Vec<String> = case.build().feed().into_iter().map(|item| item.title).collect();
    let newest: Vec<String> = (2..=31).rev().map(|day| format!("Day {day}")).collect();
    assert_eq!(titles, newest);
}
