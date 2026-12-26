use std::num::NonZeroUsize;

use model::{Change, Place};

use super::{Desk, path};
use crate::{Error, Held};

/// Everything in it with what it holds, after checking the count.
fn all(desk: &Desk) -> Vec<(String, String)> {
    desk.held();
    let all = desk.inbox.all().unwrap();
    let files = all.into_iter().filter(|(_, found)| !found.folder);
    files.map(|(path, _)| (path.to_string(), desk.read(path.as_str()))).collect()
}

fn pairs(files: &[(&str, &str)]) -> Vec<(String, String)> {
    files.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect()
}

fn built(desk: &Desk) -> bool {
    let lost = desk.inbox.begin();
    desk.inbox.built().unwrap();
    lost
}

#[test]
fn a_file_sent_again_as_it_is_takes_no_step() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    built(&desk);
    desk.send("a.md", "two").unwrap();
    built(&desk);
    let steps = desk.inbox.history().unwrap().len();
    let sent = std::time::SystemTime::UNIX_EPOCH;
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.write(0, b"two").unwrap();
    draft.date(sent).unwrap();
    draft.keep().unwrap();
    assert_eq!(desk.inbox.history().unwrap().len(), steps);
    assert_eq!(
        desk.inbox.read(&path("a.md")).unwrap().metadata().unwrap().modified().unwrap(),
        sent,
        "its date is kept"
    );
    desk.held();
    // As long, and another.
    desk.send("a.md", "new").unwrap();
    assert_eq!(desk.inbox.history().unwrap().len(), steps + 1);
    assert_eq!(desk.read("a.md"), "new");
}

#[test]
fn an_undo_brings_back_what_was_there_before_the_last_changes_and_another_takes_it_back() {
    let desk = Desk::new();
    assert!(!desk.inbox.undo(NonZeroUsize::MIN).unwrap(), "nothing was ever changed");
    desk.send("a.md", "one").unwrap();
    desk.send("notes/b.md", "two").unwrap();
    assert!(!built(&desk));
    let old = pairs(&[("a.md", "one"), ("notes/b.md", "two")]);
    desk.send("a.md", "new").unwrap();
    desk.inbox.prune(&path("notes")).unwrap();
    desk.send("c.md", "three").unwrap();
    assert!(built(&desk), "something was deleted");
    let new = pairs(&[("a.md", "new"), ("c.md", "three")]);
    assert_eq!(all(&desk), new);
    for wanted in [&old, &new, &old] {
        assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
        assert_eq!(all(&desk), *wanted);
        assert!(desk.inbox.due().unwrap(), "the site is another now");
        assert!(desk.inbox.stands(&desk.root.join("files")));
        built(&desk);
        assert!(!desk.inbox.due().unwrap());
    }
    desk.send("d.md", "four").unwrap();
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert_eq!(all(&desk), old, "what is sent after one can be undone as well");
}

#[test]
fn what_is_refused_leaves_the_last_undo_as_it_is() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    desk.inbox.folder(&path("b")).unwrap();
    desk.send("b/c.md", "two").unwrap();
    built(&desk);
    let refused = [
        desk.inbox.clear(&path("b")),
        desk.inbox.clear(&path("gone")),
        desk.inbox.prune(&path("gone")),
        desk.inbox.folder(&path("b")),
        desk.inbox.folder(&path("gone/d")),
        desk.inbox.rename(&path("a.md"), &path("gone/a.md"), false),
        desk.inbox.rename(&path("b"), &path("a.md/b"), false),
    ];
    assert!(refused.iter().all(Result::is_err), "{refused:?}");
    assert!(!desk.inbox.due().unwrap());
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert_eq!(all(&desk), [], "as before the first file");
}

#[test]
fn what_is_still_being_sent_outlasts_an_undo() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    built(&desk);
    let mut draft = desk.inbox.draft(&path("b.md")).unwrap();
    draft.write(0, b"four").unwrap();
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert_eq!(desk.inbox.held(), Held { files: 1, bytes: 4 });
    draft.keep().unwrap();
    assert_eq!(all(&desk), pairs(&[("b.md", "four")]));
}

#[test]
fn one_that_is_shut_undoes_nothing() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    desk.inbox.shut();
    assert!(matches!(*desk.inbox.undo(NonZeroUsize::MIN).unwrap_err(), Error::Shut { .. }));
    assert!(desk.inbox.find(&Place::At(path("a.md"))).is_ok());
}

#[test]
fn each_of_the_last_changes_can_be_gone_back_to_and_the_oldest_go_first() {
    let desk = Desk::new();
    let steps = |n| NonZeroUsize::new(n).unwrap();
    for text in ["1", "2", "3", "4"] {
        desk.send("a.md", text).unwrap();
        desk.send(&format!("{text}.md"), "x").unwrap();
        built(&desk);
    }
    let changes = |desk: &Desk| {
        let steps = desk.inbox.history().unwrap().into_iter();
        steps.map(|step| step.changes.into_iter().map(|(how, at)| (how, at.into_string())).collect()).collect()
    };
    let step = |n: &str| vec![(Change::New, format!("{n}.md")), (Change::Changed, "a.md".to_owned())];
    let all_steps: Vec<Vec<_>> = changes(&desk);
    assert_eq!(all_steps, [step("4"), step("3"), step("2")], "there is room for three");
    assert!(!desk.inbox.undo(steps(4)).unwrap());
    assert!(desk.inbox.undo(steps(2)).unwrap());
    let back = pairs(&[("1.md", "x"), ("2.md", "x"), ("a.md", "2")]);
    assert_eq!(all(&desk), back);
    built(&desk);
    let gone = vec![(Change::Changed, "a.md".to_owned()), (Change::Removed, "3.md".to_owned())];
    assert_eq!(changes(&desk)[0], [gone, vec![(Change::Removed, "4.md".to_owned())]].concat());
    assert!(desk.inbox.undo(steps(1)).unwrap());
    assert_eq!(all(&desk).len(), 5, "to undo it is one change");
}

#[test]
fn only_changes_that_are_still_the_last_are_reverted() {
    let desk = Desk::new();
    for text in ["1", "2"] {
        desk.send("a.md", text).unwrap();
        built(&desk);
    }
    let shown = desk.inbox.history().unwrap();
    desk.send("b.md", "x").unwrap();
    built(&desk);
    assert!(!desk.inbox.revert(&shown[..1]).unwrap() && !desk.inbox.revert(&[]).unwrap());
    assert_eq!(all(&desk).len(), 2, "nothing was done");
    let shown = desk.inbox.history().unwrap();
    assert!(desk.inbox.revert(&shown[..2]).unwrap());
    assert_eq!(all(&desk), pairs(&[("a.md", "1")]));
}

#[test]
fn what_only_old_versions_hold_takes_no_more_than_a_folder_may() {
    let desk = Desk::with(crate::Room { total_bytes: 10, changes: NonZeroUsize::new(9).unwrap(), ..super::ROOM });
    for name in ["a.md", "b.md", "c.md"] {
        desk.send(name, &"x".repeat(10)).unwrap();
        built(&desk);
        desk.inbox.remove(&path(name)).unwrap();
        built(&desk);
    }
    // The last one holds `c.md`, those before it `b.md`, and there is no room for `a.md` beside that.
    assert_eq!(desk.inbox.history().unwrap().len(), 4);
}

#[test]
fn an_undo_that_fails_is_no_change() {
    let desk = Desk::new();
    for text in ["one", "two", "three"] {
        desk.send("a.md", text).unwrap();
        built(&desk);
    }
    let two = NonZeroUsize::new(2).unwrap();
    // It cannot be said that a build is due.
    let due = &desk.inbox.places.due;
    std::fs::create_dir(due).unwrap();
    assert!(desk.inbox.undo(two).is_err());
    std::fs::remove_dir(due).unwrap();
    assert_eq!(all(&desk), pairs(&[("a.md", "three")]));
    assert!(desk.inbox.undo(NonZeroUsize::MIN).unwrap());
    assert_eq!(all(&desk), pairs(&[("a.md", "two")]), "one step is still one step");
}
