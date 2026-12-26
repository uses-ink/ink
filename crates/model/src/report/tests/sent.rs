use std::collections::BTreeMap;

use super::{Change, build, news};

#[test]
fn what_was_sent_is_news_to_who_sent_it_though_an_earlier_build_took_it_in() {
    let files = [("a.md", "a", 0), ("b.md", "b", 1), ("notes/c.md", "c", 0), ("old.md", "o", 0)];
    let (_, record) = build(&files, None);
    let (mut report, _) = build(&files, Some(&record));
    report.renew(&BTreeMap::new());
    assert_eq!(news(&report), (vec![], 4));
    let sent = [("b.md", Change::New), ("notes", Change::New), ("old.md", Change::Changed), ("gone.md", Change::New)];
    report.renew(&sent.map(|(path, change)| (path.parse().unwrap(), change)).into());
    assert_eq!(news(&report), (vec!["b.md", "notes/c.md", "old.md"], 1));
    let changes: Vec<Change> = report.files().iter().map(|file| file.change).collect();
    assert_eq!(changes, [Change::Same, Change::New, Change::New, Change::Changed]);
}
