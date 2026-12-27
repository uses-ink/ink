use std::collections::BTreeMap;

use model::{Code, Diagnostic, Dropped, Ending, Fate, Guess, Kind, Near, Path, Problem, Report, Route, Still};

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
            let notes = vec![Problem::MarkdownHtml(Dropped { tag: Some("div".to_owned()), more: 0 }).into()];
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

/// A report of these files with no address, the first `gone` of them on the site until now.
fn strays(names: &[String], gone: usize) -> Report {
    let mut report = Report::default();
    for (n, name) in names.iter().enumerate() {
        let note = if n < gone { Problem::FileGone(path(name), Still::Unlinked) } else { Problem::FileUnlinked };
        report.add(path(name), Fate::Unlinked, vec![note.into()]);
    }
    report.since(None, &BTreeMap::new()).0
}

#[test]
fn one_file_that_is_not_linked_is_told_the_line_that_would_link_it_and_the_key() {
    let drawn = draw(&strays(&["cv.pdf".to_owned()], 0));
    for said in [
        "cv.pdf is in your folder. it is on your site once a page links to it.",
        "to link to it, in a page",
        "[my cv](cv.pdf)",
        "to give out its address, in _ink.toml",
        "unlinked = [\"cv.pdf\"]",
        "1 not linked",
    ] {
        assert!(drawn.contains(said), "{said}: {drawn}");
    }
    assert!(!drawn.contains("ink.file.unlinked") && !drawn.contains("1 note"), "{drawn}");
    assert!(draw(&strays(&["my boat.jpg".to_owned()], 0)).contains("![what it shows](<my boat.jpg>)"));
}

#[test]
fn two_hundred_files_that_are_not_linked_are_one_block() {
    let names: Vec<String> = (0..200).map(|n| format!("pics/{n:03}.jpg")).collect();
    let drawn = draw(&strays(&names, 0));
    let block = "note: no page shows or links to these, so they are not on your site\n  pics/000.jpg, pics/001.jpg, \
                 pics/002.jpg, and 197 more\n  help: to show them all, on a line of its own in a page: ![](pics/)\n";
    assert!(drawn.starts_with(block), "{drawn}");
    assert!(drawn.ends_with("200 not linked\n") && drawn.lines().count() < 6, "{drawn}");
    for apart in ["a/1.jpg", "1.jpg", "pics/more/1.jpg", "pics/a.pdf"] {
        let drawn = draw(&strays(&["pics/0.jpg".to_owned(), apart.to_owned()], 0));
        assert!(drawn.contains("help: link to one") && !drawn.contains("![]("), "{drawn}");
    }
    let drawn = draw(&strays(&["my trip/1.jpg".to_owned(), "my trip/2.jpg".to_owned()], 0));
    assert!(drawn.contains("![](<my trip/>)"), "{drawn}");
}

#[test]
fn files_that_leave_the_site_together_are_said_once_after_what_was_noted() {
    let mut report = Report::default();
    report.add(path("a.md"), Fate::Skipped(Code::FrontOpen), vec![Problem::FrontOpen(None).into()]);
    for name in ["a.png", "b.png", "c.png", "d.png", "e.png", "f.png"] {
        report.add(path(name), Fate::Unlinked, vec![Problem::FileGone(path(name), Still::Unlinked).into()]);
    }
    let drawn = draw(&report.since(None, &BTreeMap::new()).0);
    let said = "warning: 6 files are off your site, for no page links to them now: a.png, b.png, c.png, and 3 more\n";
    assert!(drawn.contains(said), "{drawn}");
    assert!(drawn.find("front matter").unwrap() < drawn.find(said).unwrap(), "{drawn}");
    assert!(!drawn.contains("unlinked =") && !drawn.contains("was on your site until now"), "{drawn}");
    assert!(drawn.contains("2 warnings"), "{drawn}");
}

#[test]
fn a_file_that_leaves_the_site_alone_is_named_and_only_one_that_is_no_picture_is_told_of_the_key() {
    let (picture, pdf) = (strays(&["boat.png".to_owned()], 1), strays(&["cv.pdf".to_owned()], 1));
    assert!(draw(&picture).contains("warning: boat.png was on your site until now. no page links to it any more.\n"));
    assert!(!draw(&picture).contains("unlinked ="), "{}", draw(&picture));
    assert!(draw(&pdf).contains("any more. to keep its address: unlinked = [\"cv.pdf\"]"), "{}", draw(&pdf));
}
