//! A server killed before each thing it changes on the disk, one after the other, on its way through all that moves or
//! deletes what a writer sent; and what the next start makes of what is left.

mod backup;
mod reads;
pub(super) mod town;
pub(super) mod trace;

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};

use camino::Utf8Path;

use super::Layout;
use crate::writers::Gone;
use town::{ALL, Town, handle, tree};
use trace::{ROOT, WORK, child, points};

/// What a test told this process of itself, when it is the one to be killed.
#[expect(clippy::disallowed_methods, reason = "this is how one process tells the next, in a test")]
pub(super) fn told(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// What the process that is killed does; by itself it has nothing to do.
#[test]
fn the_one_that_is_killed() {
    let (Some(root), Some(work)) = (told(ROOT), told(WORK)) else { return };
    let town = Town(Layout::new(root));
    let wren = handle("wren");
    let steps = |steps| NonZeroUsize::new(steps).unwrap();
    match work.as_str() {
        "leave" => town.writers().leave(&wren).unwrap(),
        "close" => assert_eq!(town.writers().close(&wren).unwrap(), Gone::Closed),
        "delete" => assert!(town.writers().delete(&wren).unwrap()),
        "undo" => assert!(town.inbox(&wren).undo(steps(1)).unwrap()),
        "undo two" => assert!(town.inbox(&wren).undo(steps(2)).unwrap()),
        "publish" => town.publish(&wren, "four"),
        "settle" => town.read(&wren),
        _ => panic!("nobody does {work}"),
    }
}

/// Kills `work` at every call there is, and looks at each folder it leaves: `check` is told whether it was done.
fn killed(work: &str, swaps: bool, prepare: impl Fn(&Town), check: impl Fn(&Town, &str, bool) + Sync) {
    let first = tempfile::tempdir().unwrap();
    let first = Utf8Path::from_path(first.path()).unwrap();
    let town = Town::new(&first.join("ink"));
    prepare(&town);
    let robin = town.of(&handle("robin"));
    let whole = town.copied(&first.join("whole"));
    assert!(child(whole.0.root(), work, &first.join("seen"), swaps, None).success());
    check(&whole, &format!("{work}, done"), true);
    let seen = std::fs::read_to_string(first.join("seen")).unwrap();
    assert!(swaps || seen.contains("/aside"), "{work} swapped the folders all the same: {seen}");
    let points = points(&seen, swaps);
    assert!(points.len() > 3, "{work} changes hardly anything: {seen}");
    let next = AtomicUsize::new(0);
    let some = std::thread::available_parallelism().unwrap().get().min(8);
    std::thread::scope(|scope| {
        for _ in 0..some {
            scope.spawn(|| {
                while let Some(point) = points.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let temp = tempfile::tempdir().unwrap();
                    let temp = Utf8Path::from_path(temp.path()).unwrap();
                    let left = town.copied(&temp.join("ink"));
                    let whole = child(left.0.root(), work, &temp.join("seen"), swaps, Some(*point)).success();
                    let at = format!("{work}, killed at {point:?}");
                    assert!(!whole, "{at}: it was not");
                    check(&left, &at, whole);
                    assert_eq!(left.of(&handle("robin")), robin, "{at}: another writer's");
                }
            });
        }
    });
}

/// Takes the mark away, as a backup that went well does.
fn backed(town: &Town) {
    std::fs::remove_file(town.0.parted()).unwrap();
}

/// Nothing of wren is left but the name.
fn gone(town: &Town, at: &str) {
    let (layout, wren) = (&town.0, handle("wren"));
    assert_eq!(tree(&layout.writer(&wren)).into_keys().collect::<Vec<_>>(), ["who"], "{at}");
    for path in [layout.made(&wren), layout.built(&wren), layout.due(&wren), layout.ahead(&wren), town.name(&wren)] {
        assert!(!path.exists(), "{at}: {path} is left");
    }
    let keys = town.writers().keys().list().unwrap().there;
    assert!(!keys.iter().any(|account| account.handle == wren), "{at}: the key is left");
    assert_eq!(tree(&layout.invites()).len(), 1, "{at}: robin's alone");
    assert!(town.writers().free(&wren).is_err(), "{at}: the name is anyone's");
}

#[test]
fn one_who_leaves_is_there_whole_or_gone() {
    killed(
        "leave",
        true,
        |_| {},
        |town, at, whole| {
            let (wren, before) = (handle("wren"), town.of(&handle("wren")));
            let left = town.writers().gone(&wren).unwrap();
            town.again();
            assert!(left.is_none() || town.0.parted().exists(), "{at}: a backup from before is the last");
            match left {
                None => assert!(!whole && town.of(&wren) == before && town.served(&wren) == ALL[2], "{at}"),
                Some(_) => gone(town, at),
            }
        },
    );
}

#[test]
fn one_who_is_closed_keeps_all_they_sent_and_has_no_site() {
    killed(
        "close",
        true,
        |_| {},
        |town, at, whole| {
            let (layout, wren) = (&town.0, handle("wren"));
            let closed = town.writers().gone(&wren).unwrap() == Some(Gone::Closed);
            assert!(closed || !whole, "{at}");
            town.again();
            assert!(!closed || town.0.parted().exists(), "{at}: a backup from before is the last");
            assert_eq!(layout.site(&wren).exists(), !closed, "{at}");
            assert_eq!(town.name(&wren).exists(), !closed, "{at}");
            assert_eq!(town.states(&wren), [ALL[2], ALL[1], ALL[0], ""], "{at}");
            assert!(layout.repo(&wren).join("HEAD").exists() && layout.reads(&wren).exists(), "{at}");
            assert_eq!(
                town.writers().keys().list().unwrap().there.len(),
                2,
                "{at}: they are told, and get no other name"
            );
        },
    );
}

#[test]
fn one_who_is_deleted_is_closed_still_or_gone() {
    let close = |town: &Town| {
        assert_eq!(town.writers().close(&handle("wren")).unwrap(), Gone::Closed);
        backed(town);
    };
    killed("delete", true, close, |town, at, whole| {
        let left = town.writers().gone(&handle("wren")).unwrap().unwrap();
        town.again();
        if left == Gone::Left {
            assert!(town.0.parted().exists(), "{at}: a backup from before is the last");
            gone(town, at);
        } else {
            assert!(!whole, "{at}");
            assert_eq!(town.states(&handle("wren")), [ALL[2], ALL[1], ALL[0], ""], "{at}");
        }
    });
}

/// Of a change to the folder: it is as it was or as it is to be, all it ever was is there still, and without `scratch` it
/// is whole all the same.
fn changed(town: &Town, at: &str, whole: bool, to: &str) {
    let wren = handle("wren");
    let temp = tempfile::tempdir().unwrap();
    let backup = town.copied(&Utf8Path::from_path(temp.path()).unwrap().join("ink"));
    std::fs::remove_dir_all(backup.0.scratch()).unwrap();
    for (town, what) in [(&backup, "from a backup"), (town, "started again")] {
        town.again();
        drop(town.inbox(&wren));
        let now = town.states(&wren).remove(0);
        assert!(now == to || (now == ALL[2] && !whole), "{at}, {what}: {now}");
    }
    let states = town.states(&wren);
    assert!(ALL.iter().all(|one| states.iter().any(|state| state == one)), "{at}: {states:?}");
    // What the site does not have is known to be due.
    assert!(town.0.due(&wren).exists() || town.served(&wren) == states[0], "{at}: nobody will build it");
}

#[test]
fn an_undo_is_done_or_not() {
    for swaps in [true, false] {
        killed("undo", swaps, |_| {}, |town, at, whole| changed(town, at, whole, ALL[1]));
    }
}

#[test]
fn an_undo_of_two_steps_is_done_or_not() {
    for swaps in [true, false] {
        killed("undo two", swaps, |_| {}, |town, at, whole| changed(town, at, whole, ALL[0]));
    }
}

#[test]
fn what_is_sent_and_built_is_there_or_on_its_way() {
    killed("publish", true, |_| {}, |town, at, whole| changed(town, at, whole, "four"));
}
