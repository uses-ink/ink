use std::collections::BTreeMap;

use model::{Code, Diagnostic, Ending, Fate, Guess, Kind, Near, Path, Problem, Report, Route};

use super::{Listing, Shown};
use crate::screen::Screen;

const TEXT: &str = "# Gears\nSee [a](b.md) and [c](d.md).\n";

fn path(name: &str) -> Path {
    name.parse().unwrap()
}

fn missing(link: &str, near: &str, columns: std::ops::Range<usize>) -> Diagnostic {
    let near = Near::of(link, [near]);
    Diagnostic::on(2, Problem::LinkMissing(Guess { written: link.to_owned(), near })).within(columns)
}

fn report() -> Report {
    let mut report = Report::within(9);
    let published = Fate::Published(Kind::Page, Route::home());
    report.add(path("gears.md"), published, vec![missing("b.md", "a.md", 4..13), missing("d.md", "zzzz", 18..27)]);
    report.add(path("a.docx"), Fate::Skipped(Code::FileKind), vec![Problem::FileKind(Ending::default()).into()]);
    report.add(".git/", Fate::Hidden, Vec::new());
    report
}

fn draw(report: &Report) -> String {
    let text = |path: &Path| (path.as_str() == "gears.md").then_some(TEXT.into());
    Listing { report, site: None, rows: Shown::Glance, text }.draw(&Screen::plain())
}

#[test]
fn a_report_has_rows_then_notes_then_a_sum() {
    insta::assert_snapshot!(draw(&report().since(None, &BTreeMap::new()).0));
}

#[test]
fn what_to_do_is_said_once_for_each_kind_of_note() {
    let drawn = draw(&report());
    assert_eq!(drawn.matches("ink.link.missing").count(), 1, "{drawn}");
    assert!(drawn.contains("b.md is not in the folder") && drawn.contains("d.md is not in the folder"), "{drawn}");
    assert_eq!(drawn.matches("check the name").count(), 1, "{drawn}");
}

#[test]
fn an_empty_folder_says_so() {
    assert_eq!(draw(&Report::default()), "the folder is empty\n");
}

/// A report of `count` pages in each of three folders, two drafts and a file at the top.
fn long(count: usize) -> Report {
    let mut report = Report::within(9);
    let published = |route: &str| Fate::Published(Kind::Page, format!("/{route}/").parse().unwrap());
    for folder in ["a", "b", "日本"] {
        for page in 0..count {
            let name = format!("{folder}/{page}");
            let notes = vec![Problem::MarkdownHtml.into()];
            report.add(path(&name), published(&name), notes);
        }
    }
    report.add(path("top.md"), published("top"), Vec::new());
    report.add(path("a/_ink.toml"), Fate::Used(Kind::Settings), Vec::new());
    report.add(path("a/_old.md"), Fate::Private, Vec::new());
    report.add(path("a/plan.md"), Fate::Draft(None), Vec::new());
    report.add(path("b/plan.md"), Fate::Draft(None), Vec::new());
    report.since(None, &BTreeMap::new()).0
}

#[test]
fn a_long_report_has_a_row_for_each_folder_and_what_is_not_on_the_site() {
    insta::assert_snapshot!(draw(&long(9)));
}

#[test]
fn every_file_has_a_row_when_asked_or_when_there_are_few() {
    let all = |report: &Report| {
        Listing { report, site: None, rows: Shown::All, text: |_: &Path| None }.draw(&Screen::plain())
    };
    let many = all(&long(9));
    assert!(many.contains("a/8"), "{many}");
    assert_eq!(draw(&long(2)), all(&long(2)));
}

#[test]
fn what_is_not_on_the_site_can_be_all_that_has_a_row() {
    let off = Listing { report: &long(2), site: None, rows: Shown::Off, text: |_: &Path| None }.draw(&Screen::plain());
    assert!(off.contains("a/plan.md") && !off.contains("a/1  ") && !off.contains("a/_old.md"), "{off}");
}

#[test]
fn a_private_key_has_a_line_of_its_own_at_the_end() {
    let mut report = report();
    report.add(path("id_ed25519"), Fate::Skipped(Code::FileKey), vec![Problem::FileKey.into()]);
    let drawn = draw(&report.since(None, &BTreeMap::new()).0);
    assert!(drawn.ends_with("\u{d7} id_ed25519 holds a private key: take it out, and make a new one\n"), "{drawn}");
    assert!(drawn.find("ink.file.key") < drawn.find("ink.link.missing"), "it comes first: {drawn}");
}

#[test]
fn why_a_page_is_in_no_feed_is_said_when_the_first_one_comes() {
    let page = |report: &mut Report, name: &str| {
        let route = format!("/{}/", name.trim_end_matches(".md")).parse().unwrap();
        report.add(path(name), Fate::Published(Kind::Page, route), Vec::new());
    };
    let mut first = Report::default();
    page(&mut first, "hi.md");
    let now = BTreeMap::from([(path("hi.md"), model::Hash::of(b"hi"))]);
    let (first, record) = first.since(None, &now);
    assert!(draw(&first).contains("hi.md has no date"));
    let mut next = Report::default();
    page(&mut next, "hi.md");
    page(&mut next, "about.md");
    let (next, _) = next.since(Some(&record), &now);
    assert!(!draw(&next).contains("has no date"), "once is enough");
}
