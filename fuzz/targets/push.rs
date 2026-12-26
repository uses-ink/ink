#![no_main]
//! Any bytes from a client of git, and any steps from the process that reads its pack: the folder keeps to its room,
//! nothing gets out of it, and the answer is in lines of the protocol.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use std::sync::LazyLock;
use std::time::Duration;

use ink_git::{Intake, Limits, Repo};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use tokio::process::Command;
use tokio::runtime::{Builder, Runtime};
use within::{Within, plain};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap());

#[derive(Debug, Arbitrary)]
struct Push<'a> {
    /// Whether a change that ink takes comes first, without which the folder is never written to.
    honest: bool,
    /// The lines before the pack, each with a length that is right.
    lines: Vec<&'a [u8]>,
    /// What comes after them, and may be anything.
    rest: &'a [u8],
    steps: &'a [u8],
    live: bool,
}

impl Push<'_> {
    fn said(&self) -> Vec<u8> {
        let line = |line: &&[u8]| {
            let line = &line[..line.len().min(65_516)];
            [format!("{:04x}", line.len() + 4).as_bytes(), line].concat()
        };
        let change: &[u8] = b"0000000000000000000000000000000000000000 \
            1111111111111111111111111111111111111111 refs/heads/main\0 report-status side-band-64k";
        let lines: Vec<u8> = self.honest.then_some(&change).into_iter().chain(&self.lines).flat_map(line).collect();
        let end: &[u8] = if lines.is_empty() { b"" } else { b"0000" };
        [&lines[..], end, self.rest].concat()
    }
}

fuzz_target!(|push: Push<'_>| {
    let within = Within::new();
    let repo = Repo::open(&within.path("repo"), &within.path("incoming")).unwrap();
    let steps = within.path("steps");
    std::fs::write(&steps, push.steps).unwrap();
    let limits =
        Limits { bytes: 1 << 20, said: 1 << 17, notes: 9, wait: Duration::from_secs(2), whole: Duration::from_secs(5) };
    let said = push.said();
    let mut answer = Vec::new();
    RUNTIME.block_on(async {
        let mut intake = Intake::new(repo, within.inbox(), limits, &said[..], &mut answer);
        let unpack = |_: &Repo, _, _| {
            // It takes what it is sent: nothing here ignores SIGPIPE, as a server does.
            let mut command = Command::new("sh");
            command.args(["-c", r#"cat "$0"; exec cat >/dev/null"#]).arg(&steps);
            command
        };
        if let Ok(tally) = intake.take(unpack, async {}).await {
            if let Some(tally) = &tally {
                plain(&tally.to_string().replace('\n', " "));
            }
            let _ = intake.end(push.live).await;
        }
    });
    let mut left = &answer[..];
    while !left.is_empty() {
        let length = usize::from_str_radix(str::from_utf8(&left[..4]).unwrap(), 16).unwrap();
        left = &left[length.max(4)..];
    }
    within.check("files", &["files", "drafts", "before", "due", "repo", "incoming", "steps"]);
});
