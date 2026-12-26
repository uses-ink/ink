use std::collections::BTreeMap;

use super::super::{Diagnostic, Fate, Record, Report};
use super::build;
use crate::{Ending, Hash, Problem};

#[test]
fn a_line_that_says_something_else_is_news() {
    let one = |fate: Fate, problem: Problem, before: Option<&Record>| {
        let mut report = Report::default();
        report.add("a.md", fate, vec![problem.into()]);
        report.since(before, &BTreeMap::from([("a.md".parse().unwrap(), Hash::of(b"a"))]))
    };
    let (_, record) = one(Fate::Draft(None), Problem::FileKind(Ending::default()), None);
    let changed = |fate, problem| one(fate, problem, Some(&record)).0.files()[0].fresh;
    assert!(!changed(Fate::Draft(None), Problem::FileKind(Ending::default())));
    assert!(changed(Fate::Private, Problem::FileKind(Ending::default())), "another fate");
    assert!(changed(Fate::Draft(None), Problem::FileText), "another note in place of the first");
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
