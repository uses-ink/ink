#![no_main]
//! Any options, rules of what to leave out and names from a client of rsync: each is taken or refused, the folder
//! keeps to its room and nothing gets out of it.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a part of the tests, which use more of it and may panic")]
#[path = "../../crates/rsync/tests/hostile/said.rs"]
mod said;
#[expect(clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use std::sync::LazyLock;

use ink_rsync::{Intake, Limits};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use said::{SEED, Said, Turns};
use tokio::runtime::{Builder, Runtime};
use within::{Within, plain};

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).build().unwrap());

#[derive(Debug, Arbitrary)]
struct Upload<'a> {
    version: u8,
    excluded: bool,
    more: Vec<&'a str>,
    rules: Vec<&'a [u8]>,
    names: Vec<(&'a str, bool)>,
}

fuzz_target!(|upload: Upload<'_>| {
    let mut words: Vec<String> = ["--server", "-re.", "--delete"].map(str::to_owned).to_vec();
    words.extend(upload.excluded.then(|| "--delete-excluded".to_owned()));
    words.extend(upload.more.iter().map(|&word| word.to_owned()));
    words.extend([".", "/"].map(str::to_owned));
    let mut said = Said::default().int(27 + i32::from(upload.version % 3));
    for rule in &upload.rules {
        said = said.int(i32::try_from(rule.len()).unwrap());
        said.0.extend_from_slice(rule);
    }
    said = said.int(0).entry(".", 0, 0o040_755);
    for &(name, folder) in &upload.names {
        let name = &name.as_bytes()[..name.len().min(255)];
        said.0.extend([1, u8::try_from(name.len()).unwrap()]);
        said.0.extend(name);
        said = said.int(0).int(1_700_000_000).int(if folder { 0o040_755 } else { 0o100_644 });
    }
    let said = said.listed(0).bye().0;
    let within = Within::new();
    let inbox = within.inbox();
    std::fs::write(within.path("files/old.md"), "old").unwrap();
    let limits = Limits { said: 4096, notes: 9 };
    let intake = Intake::new(inbox, words, SEED * 2, limits, Turns(&said, false), tokio::io::sink());
    let outcome = RUNTIME.block_on(intake.run());
    plain(&outcome.tally.to_string().replace('\n', " "));
    within.check("files", &["files", "drafts", "before", "due"]);
});
