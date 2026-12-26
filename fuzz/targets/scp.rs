#![no_main]
//! Any bytes from an old scp: the folder keeps to its room, nothing gets out of it, and every answer is a zero or a
//! line that is safe to show.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[expect(clippy::unwrap_used, reason = "a target may panic")]
mod within;

use std::sync::LazyLock;

use ink_server::fuzz;
use libfuzzer_sys::fuzz_target;
use tokio::runtime::{Builder, Runtime};
use within::{Within, plain};

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).build().unwrap());

/// How scp may be run here.
const WORDS: [&[&str]; 5] =
    [&["-t", "."], &["-r", "-t", "/"], &["-d", "-t", "notes"], &["-t", "a.md"], &["-rt", "~/a/b/"]];

fuzz_target!(|bytes: &[u8]| {
    let Some((&how, said)) = bytes.split_first() else { return };
    let words = WORDS[usize::from(how) % WORDS.len()].iter().map(|&word| word.to_owned()).collect::<Vec<_>>();
    let within = Within::new();
    let mut answers = Vec::new();
    assert!(RUNTIME.block_on(fuzz::scp(within.inbox(), &words, said, &mut answers)));
    let mut left = &answers[..];
    while let Some((&code, rest)) = left.split_first() {
        left = rest;
        if code == 0 {
            continue;
        }
        assert!(code == 1 || code == 2, "an answer of kind {code}");
        let end = left.iter().position(|&byte| byte == b'\n').unwrap();
        plain(str::from_utf8(&left[..end]).unwrap());
        left = &left[end + 1..];
    }
    within.check("files", &["files", "drafts", "before", "due"]);
});
