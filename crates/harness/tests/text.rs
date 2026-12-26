//! What a case file cannot hold: bytes that are no text.

#![cfg(test)]

use ink_harness::Case;
use model::Code;

#[test]
fn a_file_that_is_no_text_is_left_out() {
    let out = Case::new("no text").bytes("a.md", b"caf\xe9").file("b.md", "B.").build();
    let _ = out.file("a.md").has(Code::FileText, None);
    out.lacks("/a/");
    let _ = out.page("/b/");
}
