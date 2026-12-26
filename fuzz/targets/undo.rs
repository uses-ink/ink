#![no_main]
//! Uploads, deletions, moves, builds, undos and restarts in any order, against a model that keeps every state: an
//! undo of so many steps brings back exactly that one, the history tells of each, what fails changes nothing, and the
//! inbox counts what is there.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;

#[path = "undo/states.rs"]
mod states;

use std::num::NonZeroUsize;
use std::sync::Arc;

use disk::{Inbox, Places, Room};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::Path;
use plain::Plain;
use states::States;
use within::{ROOM, Within};

const NAMES: [&str; 8] = ["a.md", "b.md", "old.md", "d", "d/x.md", "d/y.md", "e/f/g.md", "old.md/z"];

#[derive(Debug, Arbitrary)]
enum Op {
    Put(u8, u8, u8),
    Remove(u8),
    Move(u8, u8, bool),
    Build,
    Undo(u8),
    /// The server stops and another starts.
    Restart,
}

fn path(at: u8) -> Path {
    NAMES.iter().cycle().nth(usize::from(at)).unwrap().parse().unwrap()
}

fn room() -> Room {
    Room { changes: NonZeroUsize::new(3).unwrap(), ..ROOM }
}

fn open(within: &Within) -> Arc<Inbox> {
    Arc::new(Inbox::open(Places::under(&within.path("")), room()).unwrap())
}

fuzz_target!(|ops: Vec<Op>| {
    let within = Within::new();
    let files = within.path("files");
    let mut model = States::new(&Plain::seeded(files.as_std_path()), room());
    let mut inbox = open(&within);
    for op in ops.iter().take(48) {
        match *op {
            Op::Put(name, length, byte) => {
                // Few lengths and bytes, so that a file is often sent as it is there.
                let bytes = vec![byte % 3; usize::from(length) * 5];
                let path = path(name);
                let kept = inbox.draft(&path).and_then(|mut draft| draft.write(0, &bytes).and_then(|()| draft.keep()));
                if kept.is_ok() {
                    model.put(path.as_str(), &bytes);
                }
            }
            Op::Remove(name) => {
                if inbox.prune(&path(name)).is_ok() {
                    model.remove(path(name).as_str());
                }
            }
            Op::Move(from, to, over) => {
                if inbox.rename(&path(from), &path(to), over).is_ok() {
                    model.rename(path(from).as_str(), path(to).as_str());
                }
            }
            Op::Build => {
                let _ = inbox.begin();
                inbox.built().unwrap();
                model.build();
            }
            Op::Undo(steps) => {
                let steps = NonZeroUsize::new(usize::from(steps % 5) + 1).unwrap();
                let done = inbox.undo(steps).map_err(|error| error.to_string());
                let wanted = model.undo(steps.get());
                assert_eq!(done.as_ref().ok(), wanted.as_ref(), "{op:?}: {done:?}");
            }
            Op::Restart => {
                drop(inbox);
                inbox = open(&within);
                model.restart();
            }
        }
        let found = Plain::read(files.as_std_path());
        assert_eq!(found, model.now(), "after {op:?}");
        found.counted(&inbox);
        let told = inbox.history().unwrap().into_iter().map(|step| {
            let mut changes: Vec<_> =
                step.changes.into_iter().map(|(change, place)| (change, place.into_string())).collect();
            changes.sort_by(|a, b| a.1.cmp(&b.1));
            changes
        });
        assert_eq!(told.collect::<Vec<_>>(), model.history(), "after {op:?}");
        within.check("files", &["files", "aside", "drafts", "before", "due"]);
    }
});
