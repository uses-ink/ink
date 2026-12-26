#![no_main]
//! What the process that reads a push may say, taken over or not: the folder afterwards is what a plain model says of
//! the steps up to the first that ends it.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod plain;

use std::sync::LazyLock;
use std::time::Duration;

use ink_git::{Intake, Limits, Repo};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use plain::Plain;
use serde_json::json;
use tokio::io::AsyncWriteExt as _;
use tokio::process::Command;
use tokio::runtime::{Builder, Runtime};
use within::{ROOM, Within};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

const NAMES: [&str; 13] =
    ["a.md", "old.md", "d/x.md", "d", "d/y.md", "e/f/g.md", "old.md/z", "../up", "", "a\\b", "/a", "e", "h/i/j/k/l/m"];

/// A change to `main` from nothing, and the end of the changes.
const CHANGE: &[u8] = b"00740000000000000000000000000000000000000000 \
    1111111111111111111111111111111111111111 refs/heads/main\0 report-status0000";

#[derive(Debug, Arbitrary)]
enum Step<'a> {
    File {
        name: u8,
        length: u16,
        byte: u8,
    },
    Gone(u8),
    Whole,
    End,
    /// A line of anything, after which nothing is taken.
    Junk(&'a [u8]),
}

fn name(at: u8) -> &'static str {
    NAMES[usize::from(at) % NAMES.len()]
}

fuzz_target!(|steps: Vec<Step<'_>>| {
    let within = Within::new();
    let mut model = Plain::seeded(within.path("files").as_std_path());
    let mut told = Vec::new();
    let mut ended = false;
    for step in steps.iter().take(32) {
        let line = |step: serde_json::Value| format!("{step}\n").into_bytes();
        match step {
            Step::File { name: at, length, byte } => {
                let (called, bytes) = (name(*at), vec![*byte; usize::from(*length % 1100)]);
                told.extend(line(json!({"file": {"name": called, "bytes": bytes.len()}})));
                told.extend(&bytes);
                // One of more bytes than a file may have ends it.
                ended |= bytes.len() as u64 > ROOM.file_bytes;
                if !ended
                    && let Ok(path) = called.parse::<model::Path>()
                    && model.file(path.as_str()) != Some(&bytes)
                {
                    model.put(path.as_str(), &bytes, ROOM);
                }
            }
            Step::Gone(at) => {
                told.extend(line(json!({"gone": {"name": name(*at)}})));
                if !ended && let Ok(path) = name(*at).parse::<model::Path>() {
                    model.take(path.as_str());
                }
            }
            Step::Whole => told.extend(line(json!("whole"))),
            Step::End => {
                told.extend(line(json!("end")));
                ended = true;
            }
            Step::Junk(bytes) => {
                told.extend(bytes.iter().filter(|&&byte| byte != b'\n'));
                told.extend(b"}\n");
                ended = true;
            }
        }
    }
    let repo = Repo::open(&within.path("repo"), &within.path("incoming")).unwrap();
    let file = within.path("steps");
    std::fs::write(&file, told).unwrap();
    let inbox = within.inbox();
    let limits =
        Limits { bytes: 1 << 20, said: 1 << 17, notes: 9, wait: Duration::from_secs(2), whole: Duration::from_secs(5) };
    RUNTIME.block_on(async {
        let (mut near, far) = tokio::io::duplex(1 << 16);
        // Held open: a client that hangs up before the pack is read is another matter.
        near.write_all(CHANGE).await.unwrap();
        let mut answer = Vec::new();
        let mut intake = Intake::new(repo, inbox.clone(), limits, far, &mut answer);
        let unpack = |_: &Repo, _, _| {
            let mut command = Command::new("sh");
            command.args(["-c", r#"cat "$0"; exec cat >/dev/null"#]).arg(&file);
            command
        };
        let _ = intake.take(unpack, async {}).await;
    });
    model.check(within.path("files").as_std_path(), &inbox);
});
