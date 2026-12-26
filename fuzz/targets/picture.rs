#![no_main]
//! Any bytes in a picture, whatever kind it says it is.

use harness::Case;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let case = Case::new("picture").file("a.md", "![one](a.png) ![two](b.svg)");
    let _ = case.bytes("a.png", bytes).bytes("b.svg", bytes).build();
});
