mod sent;

use std::collections::BTreeMap;

use super::{Change, Diagnostic, Fate, Filed, Kind, Record, Report, Sole};
use crate::{Code, Hash, Path, Problem, Route};

/// A build of files, each its name, its text and how many notes it has, after the build that left `before`.
fn build(files: &[(&str, &str, usize)], before: Option<&Record>) -> (Report, Record) {
    let mut report = Report::default();
    let mut now = BTreeMap::new();
    for (name, text, notes) in files {
        let path: Path = name.parse().unwrap();
        let noted = std::iter::repeat_n(Problem::PictureAlt(None).into(), *notes).collect();
        report.add(path.clone(), Fate::Used(Kind::Page), noted);
        now.insert(path, Hash::of(text.as_bytes()));
    }
    report.since(before, &now)
}

/// The names of the files with something to say, and how many are left out.
fn news(report: &Report) -> (Vec<&str>, usize) {
    let (told, same) = report.news();
    (told.map(|file| file.name.as_str()).collect(), same)
}

#[test]
fn a_report_after_another_has_only_what_is_new_to_say() {
    let (first, record) = build(&[("a.md", "a", 0), ("b.md", "b", 1), ("c.md", "c", 0)], None);
    assert_eq!(news(&first), (vec!["a.md", "b.md", "c.md"], 0));
    let (same, _) = build(&[("a.md", "a", 0), ("b.md", "b", 1), ("c.md", "c", 0)], Some(&record));
    assert_eq!(news(&same), (vec![], 3));
    // A link in `a.md` broke because `c.md` is gone.
    let (next, left) = build(&[("a.md", "a", 1), ("b.md", "b2", 1), ("d.md", "d", 0)], Some(&record));
    assert_eq!(news(&next), (vec!["a.md", "b.md", "c.md", "d.md"], 0));
    let changes: Vec<Change> = next.files().iter().map(|file| file.change).collect();
    assert_eq!(changes, [Change::Same, Change::Changed, Change::Removed, Change::New]);
    // What is gone was told, and is not looked for again.
    let (after, _) = build(&[("a.md", "a", 1), ("b.md", "b2", 1), ("d.md", "d", 0)], Some(&left));
    assert_eq!(news(&after), (vec![], 3));
}

#[test]
fn a_line_that_says_something_else_is_news() {
    let one = |fate: Fate, problem: Problem, before: Option<&Record>| {
        let mut report = Report::default();
        report.add("a.md", fate, vec![problem.into()]);
        report.since(before, &BTreeMap::from([("a.md".parse().unwrap(), Hash::of(b"a"))]))
    };
    let (_, record) = one(Fate::Draft(None), Problem::FileKind, None);
    let changed = |fate, problem| one(fate, problem, Some(&record)).0.files()[0].fresh;
    assert!(!changed(Fate::Draft(None), Problem::FileKind));
    assert!(changed(Fate::Private, Problem::FileKind), "another fate");
    assert!(changed(Fate::Draft(None), Problem::FileText), "another note in place of the first");
}

#[test]
fn a_record_reads_back_from_its_text() {
    let (_, mut record) = build(&[("a b.md", "a", 2), ("notes/é.md", "b", 0)], None);
    let (path, jpeg): (Path, Route) = ("notes/é.md".parse().unwrap(), "/notes/é.md-16w.jpg".parse().unwrap());
    record.promise(None, [(&path, &jpeg)]);
    assert!(record.promised(&path, &jpeg));
    let text = serde_json::to_string(&record).unwrap();
    assert_eq!(serde_json::from_str::<Record>(&text).unwrap(), record);
    assert!(serde_json::from_str::<Record>(r#"{"a.md":{"hash":"abc","told":"abc"}}"#).is_err());
}

#[test]
fn a_record_written_before_jpegs_were_noted_still_loads() {
    let text = format!(r#"{{"a.md":{{"hash":"{0}","told":"{0}","fate":{{"used":"page"}}}}}}"#, Hash::of(b"a"));
    assert_eq!(serde_json::to_string(&serde_json::from_str::<Record>(&text).unwrap()).unwrap(), text);
}

#[test]
fn a_file_refused_twice_is_told_once() {
    let refused = |before: Option<&Record>| {
        let mut report = Report::default();
        report.leave("big.md", Problem::FileName, Vec::new());
        report.since(before, &BTreeMap::new())
    };
    let (first, record) = refused(None);
    assert_eq!(news(&first), (vec!["big.md"], 0));
    assert_eq!(news(&refused(Some(&record)).0), (vec![], 1));
}

#[test]
fn columns_are_cut_to_their_line_and_to_whole_letters() {
    let text = "one\n三三\n";
    let on = |columns| Diagnostic::on(2, Problem::FileName).within(columns).span(text);
    assert_eq!((on(0..3).map(|at| &text[at]), on(1..99).map(|at| &text[at])), (Some("三"), Some("三三")));
}

/// The bytes that what is filed takes on its way out, when it may take `most`.
fn sent(report: &Report, most: usize) -> (usize, usize) {
    let filed = Filed::all(report, most).files;
    (filed.len(), serde_json::to_vec(&filed).unwrap().len())
}

#[test]
fn what_is_filed_takes_no_more_bytes_than_it_may() {
    let mut short = Report::default();
    for letter in ('a'..='z').chain('\u{e0}'..='\u{ff}') {
        short.add(letter.to_string().parse::<Path>().unwrap(), Fate::Used(Kind::Page), Vec::new());
    }
    // Each letter of these takes several on the way, as text in JSON.
    let mut escaped = Report::default();
    for nth in 0..40 {
        // Such a name is left out, and is told of all the same.
        let name = format!("{nth} \"\u{e9}\u{4e16}\u{1}\t\\.md");
        let problem = Problem::NameDate { text: "\"\u{1}\u{2}\t\u{4e16}\"".repeat(4) };
        escaped.leave(name.as_str(), problem, Vec::new());
    }
    for report in [short, escaped] {
        for most in [0, 64, 500, 4096] {
            let (files, bytes) = sent(&report, most);
            assert!(bytes <= most.max(2), "{files} files in {bytes} bytes, of {most}");
        }
        assert!(sent(&report, 1 << 20).0 > 30, "all of them where there is room");
    }
}

#[test]
fn one_that_takes_too_much_room_leaves_the_others_their_places_and_a_key_comes_first() {
    let mut report = Report::default();
    let long = Problem::NameDate { text: "\"".repeat(1 << 20) };
    report.add("a.md", Fate::Used(Kind::Page), vec![long.into()]);
    report.add("gears.md", Fate::Used(Kind::Page), vec![Problem::PictureAlt(None).into()]);
    report.leave("id_x", Problem::FileKey, Vec::new());
    let told = |most| {
        let filing = Filed::all(&report, most);
        (filing.files.iter().map(|filed| filed.name.clone()).collect::<Vec<_>>(), filing.left)
    };
    assert_eq!(told(1 << 20), (vec!["id_x".to_owned(), "a.md".to_owned(), "gears.md".to_owned()], 0));
    assert_eq!(told(400), (vec!["id_x".to_owned(), "gears.md".to_owned()], 1));
    let says =
        Filed::all(&report, 1 << 20).files.iter().flat_map(|filed| &filed.notes).map(|note| note.says.len()).max();
    assert!(says.is_some_and(|most| most < 1000), "{says:?}");
}

#[test]
fn a_report_reads_as_a_line_for_each_file_with_its_notes_under_it() {
    let mut report = Report::within(2);
    let notes = [
        (3, Problem::FileName),
        (1, Problem::PictureAlt(None)),
        (2, Problem::PictureAlt(None)),
        (4, Problem::FileName),
    ];
    let notes = notes.map(|(line, problem)| Diagnostic::on(line, problem)).to_vec();
    report.add("notes/a.md", Fate::Used(Kind::Page), notes);
    report.add("b.md", Fate::Hidden, Vec::new());
    let (report, _) = report.since(None, &BTreeMap::new());
    let file = report.find("notes/a.md").unwrap();
    assert_eq!((report.find("b.md").unwrap().name.as_str(), report.diagnostics().count()), ("b.md", 2));
    assert_eq!(file.more.count(), 2);
    let text = report.to_string();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..2], ["b.md        hidden", "notes/a.md  page"]);
    assert!(lines[2].starts_with("              line 1: ") && lines[2].ends_with("[ink.picture.alt]"), "{text}");
    assert_eq!(lines[4], "              and 2 more");
    let at = |path: &str| report.line(&path.parse().unwrap()).is_some();
    assert_eq!([at("notes"), at("notes/a.md"), at("note"), at("c.md")], [true, true, false, false]);
}

#[test]
fn one_file_alone_that_was_sent_is_named_by_where_it_went() {
    let sole = |fate: Fate, others: usize| {
        let mut report = Report::default();
        report.add("a.md", fate, Vec::new());
        (0..others).for_each(|at| {
            report.add(format!("{at}.md").as_str(), Fate::Hidden, Vec::new());
        });
        report.since(None, &BTreeMap::new()).0.sole()
    };
    let route: Route = "/a/".parse().unwrap();
    assert_eq!(sole(Fate::Published(Kind::Page, route.clone()), 0), Some(Sole::At(route.clone())));
    assert_eq!(sole(Fate::Draft(Some(route.clone())), 0), Some(Sole::Draft(route.clone())));
    assert_eq!(sole(Fate::Skipped(Code::FileName), 0), Some(Sole::Off("a.md".parse().unwrap())));
    assert_eq!((sole(Fate::Hidden, 0), sole(Fate::Published(Kind::Page, route), 1)), (None, None));
}

#[test]
fn a_name_that_is_no_path_is_news_when_it_has_something_to_say() {
    let fresh = |most, notes: Vec<Diagnostic>, before: Option<&Record>| {
        let mut report = Report::within(most);
        report.add("back\\slash", Fate::Hidden, notes);
        report.since(before, &BTreeMap::new()).0.files()[0].fresh
    };
    let (_, before) = build(&[], None);
    assert!(fresh(1, Vec::new(), None));
    assert!(!fresh(1, Vec::new(), Some(&before)));
    assert!(fresh(1, vec![Problem::FileName.into()], Some(&before)));
    assert!(fresh(0, vec![Problem::FileName.into()], Some(&before)), "even one that is only counted");
}

#[test]
fn what_is_only_counted_is_counted_whole() {
    let mut report = Report::within(1);
    let (warning, note) = (Problem::FileName, Problem::MarkdownHtml);
    let notes = [(1, warning.clone()), (2, warning), (3, note.clone()), (4, note)];
    let notes = notes.map(|(line, problem)| Diagnostic::on(line, problem)).to_vec();
    report.add("a.md", Fate::Used(Kind::Page), notes);
    let (report, _) = report.since(None, &BTreeMap::new());
    assert!(report.to_string().contains("and 3 more"), "{report}");
}
