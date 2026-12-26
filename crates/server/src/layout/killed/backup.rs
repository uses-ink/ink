//! A backup that is read while a writer sends, undoes or leaves: with one step done before each thing it opens. What a start
//! makes of it is the folder as it was before the step or after it. That holds for each file: of a folder with several, a copy may
//! have one from before and one from after.

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

use camino::Utf8Path;

use crate::writers::Gone;

use super::town::{Town, handle, tree};
use super::trace::child;

/// Copies a folder but for `scratch` in the order of the names, as restic reads. Before each thing that is opened `then` is
/// told how many were.
fn read(from: &Utf8Path, to: &Utf8Path, opened: &mut usize, then: &dyn Fn(usize)) {
    let mut open = || {
        then(*opened);
        *opened += 1;
    };
    open();
    std::fs::create_dir_all(to).unwrap();
    // What went since the folder it is in was opened is left out.
    let Ok(all) = from.read_dir_utf8() else { return };
    let mut all: Vec<_> = all.map(|entry| entry.unwrap().into_path()).collect();
    all.sort();
    for path in all.into_iter().filter(|path| path.file_name() != Some("scratch")) {
        let to = to.join(path.file_name().unwrap());
        if path.is_dir() {
            read(&path, &to, opened, then);
        } else {
            then(*opened);
            *opened += 1;
            if let Ok(text) = std::fs::read(&path) {
                std::fs::write(to, text).unwrap();
            }
        }
    }
}

/// All there is once a server has started on a copy without `scratch`.
fn started(copy: &Town) -> Vec<(String, Vec<u8>)> {
    copy.again();
    let root = copy.0.root();
    tree(root).into_iter().filter(|(path, _)| !path.starts_with("scratch")).collect()
}

/// Reads a backup of `town` with `step` done before each thing that is opened.
fn across(town: &Town, what: &str, step: impl Fn(&Town) + Sync) {
    let temp = tempfile::tempdir().unwrap();
    let temp = Utf8Path::from_path(temp.path()).unwrap();
    let copied = |from: &Town, name: &str| {
        read(from.0.root(), &temp.join(name), &mut 0, &|_| {});
        Town(super::Layout::new(temp.join(name)))
    };
    let before = started(&copied(town, "before"));
    let done = town.copied(&temp.join("done"));
    step(&done);
    let after = started(&copied(&done, "after"));
    assert_ne!(before, after, "{what} changes nothing");
    let mut count = 0;
    read(town.0.root(), &temp.join("count"), &mut count, &|_| {});
    assert!(count > 20, "{what}: {count} is hardly anything");
    let next = AtomicUsize::new(0);
    let one = || {
        let point = next.fetch_add(1, Ordering::Relaxed);
        if point >= count {
            return false;
        }
        let live = town.copied(&temp.join(format!("{point}-live")));
        let copy = temp.join(format!("{point}-copy"));
        read(live.0.root(), &copy, &mut 0, &|opened| {
            if opened == point {
                step(&live);
            }
        });
        let got = started(&Town(super::Layout::new(copy)));
        assert!(got == before || got == after, "{what}, before {point} of {count}: {:?}", names(&got));
        true
    };
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().unwrap().get().min(8) {
            scope.spawn(|| while one() {});
        }
    });
}

fn names(all: &[(String, Vec<u8>)]) -> Vec<&str> {
    all.iter().map(|(name, _)| name.as_str()).collect()
}

#[test]
fn a_backup_read_across_a_step_starts_as_before_it_or_after_it() {
    let temp = tempfile::tempdir().unwrap();
    let town = Town::new(&Utf8Path::from_path(temp.path()).unwrap().join("ink"));
    let wren = handle("wren");
    across(&town, "a leave", |town| town.writers().leave(&wren).unwrap());
    across(&town, "a close", |town| assert_eq!(town.writers().close(&wren).unwrap(), Gone::Closed));
    across(&town, "an undo", |town| assert!(town.inbox(&wren).undo(NonZeroUsize::MIN).unwrap()));
    across(&town, "an upload", |town| town.publish(&wren, "four"));
    town.writers().close(&wren).unwrap();
    across(&town, "a delete", |town| assert!(town.writers().delete(&wren).unwrap()));
}

/// A backup that took the mark just before the change has them as they were: there is a new mark after it.
#[test]
fn a_backup_in_the_middle_is_not_the_last() {
    for work in ["leave", "close", "delete"] {
        let temp = tempfile::tempdir().unwrap();
        let temp = Utf8Path::from_path(temp.path()).unwrap();
        let (town, wren) = (Town::new(&temp.join("ink")), handle("wren"));
        if work == "delete" {
            town.writers().close(&wren).unwrap();
        }
        assert!(child(town.0.root(), work, &temp.join("seen"), true, None).success());
        let seen = std::fs::read_to_string(temp.join("seen")).unwrap();
        let last = |path: &Utf8Path| {
            let to = format!("\"{path}\"");
            let lines = seen.lines().enumerate();
            lines.filter(|(_, line)| line.contains("rename") && line.contains(&to)).map(|(n, _)| n).max().unwrap()
        };
        assert!(last(&town.0.parted()) > last(&town.0.who(&wren)), "{work}: {seen}");
    }
}
