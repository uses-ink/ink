#![no_main]
//! An upload by rsync, said by one that answers what it is asked: each path of the folder is as it was or as it was
//! sent, and when nothing was refused all of it is what a plain model says.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[path = "upload/client.rs"]
mod client;
#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;

use std::collections::BTreeMap;
use std::sync::LazyLock;

use client::{Client, Entry};
use ink_rsync::{Intake, Limits};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use plain::Plain;
use tokio::runtime::{Builder, Runtime};
use within::Within;

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

const NAMES: [&str; 9] = ["a.md", "b.md", "old.md", "d", "d/x.md", "d/y.md", "e", "e/f.md", "old.md/z"];

#[derive(Debug, Arbitrary)]
struct Sent {
    name: u8,
    /// `None` for a folder.
    file: Option<(u16, u8)>,
    /// Whether it comes with a sum that is wrong, both times it is asked for.
    wrong: bool,
}

#[derive(Debug, Arbitrary)]
struct Session {
    sent: Vec<Sent>,
    delete: bool,
    /// Whether the client could not read all of its files.
    unread: bool,
    /// After how many files the connection goes.
    cut: Option<u8>,
}

/// The list a client has of these: each folder above a file is in it, and nothing is under a file.
fn list(sent: &[Sent]) -> BTreeMap<String, Entry> {
    let mut list: BTreeMap<String, Entry> = BTreeMap::new();
    for one in sent.iter().take(8) {
        let name = NAMES[usize::from(one.name) % NAMES.len()];
        let above: Vec<&str> = name.match_indices('/').map(|(at, _)| &name[..at]).collect();
        let under = above.iter().any(|above| list.get(*above).is_some_and(|entry| entry.bytes.is_some()));
        let bytes = one.file.map(|(length, byte)| vec![byte; usize::from(length % 1100)]);
        let over = bytes.is_some() && list.keys().any(|other| other.starts_with(&format!("{name}/")));
        if under || over {
            continue;
        }
        for above in above {
            list.entry(above.to_owned()).or_insert(Entry { bytes: None, wrong: false });
        }
        list.entry(name.to_owned()).or_insert(Entry { bytes, wrong: one.wrong });
    }
    list
}

fuzz_target!(|session: Session| {
    let list = list(&session.sent);
    let within = Within::new();
    let files = within.path("files");
    let before = Plain::seeded(files.as_std_path());
    let inbox = within.inbox();
    let words = ["--server", "--delete", "--partial", "-re.", ".", "/"];
    let words = words.into_iter().filter(|word| session.delete || *word != "--delete").map(str::to_owned).collect();
    let client = Client { list: &list, delete: session.delete, unread: session.unread, cut: session.cut };
    let (near, far) = tokio::io::duplex(1 << 16);
    let outcome = RUNTIME.block_on(async {
        let (from, to) = tokio::io::split(far);
        let intake = Intake::new(inbox.clone(), words, 14, Limits { said: 4096, notes: 9 }, from, to);
        let (outcome, ()) = tokio::join!(intake.run(), client.run(near));
        outcome
    });
    let after = Plain::read(files.as_std_path());
    after.counted(&inbox);
    within.check("files", &["files", "drafts", "before", "due"]);
    for (path, now) in &after.0 {
        let sent = list.get(path).is_some_and(|entry| entry.bytes == *now && !(entry.wrong && now.is_some()));
        assert!(sent || before.0.get(path) == Some(now), "{path} is neither as it was nor as it was sent");
    }
    let swept = session.delete && !session.unread;
    let under = |path: &str, folder: &str| path.starts_with(&format!("{folder}/"));
    for path in before.0.keys().filter(|path| !after.0.contains_key(*path)) {
        // A file sent makes way for itself: what was under its name goes, and a file that was above it.
        let way = list.iter().any(|(sent, entry)| if entry.bytes.is_some() { under(path, sent) } else { sent == path });
        assert!(swept && !list.contains_key(path) || way, "{path} is gone");
    }
    let clean = outcome.ended.is_ok() && outcome.tally.notes.is_empty() && !outcome.tally.short;
    if !clean || session.cut.is_some() || list.values().any(|entry| entry.wrong && entry.bytes.is_some()) {
        return;
    }
    let mut ideal = before.clone();
    if swept {
        ideal.0.retain(|path, _| list.contains_key(path) || list.keys().any(|sent| under(sent, path)));
    }
    for (path, entry) in &list {
        if entry.bytes.is_some() {
            ideal.0.retain(|other, _| !under(other, path));
        }
        ideal.0.insert(path.clone(), entry.bytes.clone());
    }
    assert_eq!(after, ideal, "nothing was refused, and the folder is not what was sent");
});
