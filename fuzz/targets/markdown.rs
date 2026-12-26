#![no_main]
//! Any bytes in a post, a readme and a footer, front matter included.

mod away;

use away::away;
use harness::Case;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &[u8]| {
    let text = &away(text)[..];
    let case = Case::new("markdown").bytes("2026-01-02-a.md", text).bytes("notes/_readme.md", text);
    let _ = case.bytes("_footer.md", text).file("b.md", "[a](2026-01-02-a.md) [n](notes/)").settle();
});
