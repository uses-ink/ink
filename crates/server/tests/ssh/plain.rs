//! When a `.txt` file is told that it is no page.

use crate::town::Town;
use crate::words::said;

#[test]
fn a_text_file_named_as_a_page_before_its_ending_is_told_how_to_make_it_one() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    for (name, page) in [("notes.md.txt", "name it notes.md"), ("Bread.MARKDOWN.txt", "name it Bread.MARKDOWN")] {
        let done = town.ssh("wren", &[name], b"One.\n");
        assert!(done.err.contains("not a page") && done.err.contains(page), "{}", done.err);
        assert!(!done.err.contains("to give out its address"), "told twice: {}", done.err);
    }
}

#[test]
fn a_text_file_is_told_no_name_that_another_file_has() {
    let town = Town::new();
    town.write("site/notes.md", "Two.\n");
    town.write("site/notes.md.txt", "One.\n");
    let done = town.scp("wren", &["-r", "site/."], "/");
    assert!(done.ok() && !done.err.contains("name it notes.md"), "{}", done.err);
}

#[test]
fn a_site_of_text_files_and_no_page_is_told_how_to_make_one() {
    let err = said("first.txt", "One.\n");
    assert!(err.contains("not a page") && err.contains("name it first.md"), "{err}");
}

#[test]
fn a_text_file_handed_out_by_its_address_or_linked_to_is_told_nothing() {
    let town = Town::new();
    town.write("site/robots.txt", "User-agent: *\n");
    town.write("site/print.txt", "4A3B 09FF\n");
    town.write("site/list.txt", "bread\n");
    town.write("site/old.md.txt", "bread\n");
    town.write("site/hi.md", "[the list](list.txt) and [as it was](old.md.txt)\n");
    let done = town.scp("wren", &["-r", "site/."], "/");
    assert!(done.ok() && !done.err.contains("not a page"), "{}", done.err);
}
