#![no_main]
//! Packs as a grammar makes them: files, trees and commits, deltas on deltas, and sizes that lie. A push is refused
//! whole, or what is said is exactly the files of the commit that was pushed, byte for byte.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[path = "unpack/grammar.rs"]
mod grammar;
#[path = "unpack/said.rs"]
mod said;

use camino::Utf8PathBuf;
use grammar::Plan;
use ink_git::Unpack;
use libfuzzer_sys::fuzz_target;

const FILE_BYTES: u64 = 4096;
const FILES: usize = 64;

fuzz_target!(|plan: Plan<'_>| {
    let made = plan.make();
    let temp = tempfile::tempdir().unwrap();
    let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
    for folder in ["objects/pack", "incoming/pack"] {
        std::fs::create_dir_all(at(folder)).unwrap();
    }
    let (objects, incoming) = (at("objects"), at("incoming"));
    let unpack = Unpack { objects, incoming, tip: made.tip, old: made.old, files: FILES, file_bytes: FILE_BYTES };
    let mut out = Vec::new();
    // What is wrong with a push is said, not an error.
    unpack.run(&mut &*made.pack, &mut out).unwrap();
    said::check(&out, &made);
});
