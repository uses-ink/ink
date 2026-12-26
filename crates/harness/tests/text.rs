//! What a case file cannot hold: bytes that are no text, and what is said the second time.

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

#[test]
fn a_name_that_was_asked_about_once_is_let_be() {
    let built = Case::new("near").file("footer.md", "# Footer\n").build();
    let news = |built: &ink_harness::Outcome| {
        built.lines().news().0.map(|file| file.name.as_str().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(news(&built), ["footer.md"]);
    let built = built.then().build();
    assert_eq!(news(&built), [""; 0], "the same folder again");
    let built = built.then().file("bread.md", "Rye.\n").build();
    assert_eq!(news(&built), ["bread.md"], "another file");
}
