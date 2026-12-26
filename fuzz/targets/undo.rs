#![no_main]
//! Uploads, deletions, moves, builds, undos and restarts in any order: an undo brings back a state the folder was in,
//! one more takes it back, what fails changes nothing, and the inbox counts what is there.

#![expect(clippy::unwrap_used, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;

use std::num::NonZeroUsize;
use std::sync::Arc;

use disk::{Inbox, Places, Room};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::Path;
use plain::Plain;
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

fn open(within: &Within) -> Arc<Inbox> {
    let room = Room { changes: NonZeroUsize::new(3).unwrap(), ..ROOM };
    Arc::new(Inbox::open(Places::under(&within.path("")), room).unwrap())
}

fuzz_target!(|ops: Vec<Op>| {
    let within = Within::new();
    let files = within.path("files");
    let mut now = Plain::seeded(files.as_std_path());
    let mut inbox = open(&within);
    let mut seen = vec![now.clone()];
    // What the folder was before the undo that was just done, of one step.
    let mut back: Option<Plain> = None;
    for op in ops.iter().take(32) {
        let undone = back.take();
        let done = match *op {
            Op::Put(name, length, byte) => {
                let bytes = vec![byte % 3; usize::from(length) * 5];
                inbox
                    .draft(&path(name))
                    .and_then(|mut draft| draft.write(0, &bytes).and_then(|()| draft.keep()))
                    .is_ok()
            }
            Op::Remove(name) => inbox.prune(&path(name)).is_ok(),
            Op::Move(from, to, over) => inbox.rename(&path(from), &path(to), over).is_ok(),
            Op::Build => {
                let _ = inbox.begin();
                inbox.built().unwrap();
                back = undone;
                true
            }
            Op::Undo(steps) => {
                let steps = NonZeroUsize::new(usize::from(steps % 4) + 1).unwrap();
                let done = inbox.undo(steps);
                if matches!(done, Ok(true)) {
                    let found = Plain::read(files.as_std_path());
                    assert!(seen.contains(&found), "undone to what the folder never was: {found:?}");
                    assert_ne!(found, now, "it says it undid, and changed nothing");
                    if let Some(before) = undone.filter(|_| steps == NonZeroUsize::MIN) {
                        assert_eq!(found, before, "one more does not take the last back");
                    }
                    back = (steps == NonZeroUsize::MIN).then(|| now.clone());
                    true
                } else {
                    false
                }
            }
            Op::Restart => {
                drop(inbox);
                inbox = open(&within);
                back = undone;
                true
            }
        };
        let found = Plain::read(files.as_std_path());
        found.counted(&inbox);
        assert!(done && !matches!(op, Op::Build | Op::Restart) || found == now, "{op:?} changed the folder");
        now = found;
        seen.push(now.clone());
        within.check("files", &["files", "aside", "drafts", "before", "due"]);
    }
});
