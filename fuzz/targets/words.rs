#![no_main]
//! Any command of an ssh session: it is read or refused in words that are safe to show, and the words of an rsync
//! among them are taken or refused without a hang.

#![expect(clippy::unwrap_used, reason = "a target: a panic is what it finds")]

#[expect(dead_code, clippy::unwrap_used, reason = "a part of the tests, which use more of it and may panic")]
#[path = "../../crates/rsync/tests/hostile/said.rs"]
mod said;
#[expect(clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use std::sync::LazyLock;

use ink_rsync::{Intake, Limits};
use ink_server::fuzz;
use libfuzzer_sys::fuzz_target;
use said::{SEED, Said, Turns};
use tokio::runtime::{Builder, Runtime};
use within::{Within, plain};

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Builder::new_multi_thread().worker_threads(1).build().unwrap());

fuzz_target!(|line: &[u8]| {
    let command = fuzz::command(line);
    if let Some(refusal) = &command.refusal {
        plain(refusal);
        assert!(!refusal.contains('\n') && refusal.len() < 16 * line.len() + 400, "{refusal}");
    }
    command.names.iter().for_each(|name| plain(name));
    if let Some(words) = command.rsync {
        let within = Within::new();
        let said = Said::hello().listed(0).bye().0;
        let limits = Limits { said: 4096, notes: 9 };
        let intake = Intake::new(within.inbox(), words, SEED * 2, limits, Turns(&said, false), tokio::io::sink());
        let outcome = RUNTIME.block_on(intake.run());
        plain(&outcome.tally.to_string().replace('\n', " "));
        within.check("files", &["files", "drafts", "before", "due"]);
    }
});
