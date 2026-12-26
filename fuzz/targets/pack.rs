#![no_main]
//! Any bytes as a commit, a tree and a pack that a client of git sends.

#[expect(dead_code, clippy::unwrap_used, reason = "a part of the tests, which use more of it and may panic")]
#[path = "../../crates/git/tests/hostile/pack.rs"]
mod pack;

use gix_hash::ObjectId;
use gix_object::Kind;
use libfuzzer_sys::fuzz_target;
use pack::{Pack, read};

fuzz_target!(|bytes: &[u8]| {
    let mut whole = Pack::default();
    let _ = whole.add(Kind::Blob, b"Hi.\n");
    let tree = whole.add(Kind::Tree, bytes);
    let tip = whole.commit(tree);
    let _ = read(&whole.end(), tip);
    let mut alone = Pack::default();
    let commit = alone.add(Kind::Commit, bytes);
    let _ = read(&alone.end(), commit);
    let _ = read(bytes, ObjectId::null(gix_hash::Kind::Sha1));
});
