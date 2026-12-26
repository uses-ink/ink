#![no_main]
//! Any bytes from a client of rsync, once it has said hello. The last byte says whether it compresses.

#[expect(clippy::unwrap_used, reason = "a part of the tests, which may panic")]
#[path = "../../crates/rsync/tests/hostile/desk.rs"]
mod desk;
#[expect(dead_code, clippy::unwrap_used, reason = "a part of the tests, which use more of it and may panic")]
#[path = "../../crates/rsync/tests/hostile/said.rs"]
mod said;

use desk::Desk;
use libfuzzer_sys::fuzz_target;
use said::Said;

fuzz_target!(|bytes: &[u8]| {
    let Some((&last, bytes)) = bytes.split_last() else { return };
    let mut desk = Desk::new();
    if last & 1 == 1 {
        desk.flags = "-rze.";
    }
    let mut said = Said::hello().0;
    said.extend_from_slice(bytes);
    let _ = desk.send(&said);
    let _ = desk.names();
    assert!(desk.inbox.held().files <= 5);
});
