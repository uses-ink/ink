//! What a writer shows to a few before it is on their site.

use crate::town::{Done, Town};

fn address(done: &Done) -> String {
    let said = [done.out.as_str(), &done.err].concat();
    let address = said.split_whitespace().find(|word| word.starts_with("/drafts/"));
    address.unwrap_or_else(|| panic!("no draft has an address: {said}")).to_owned()
}

#[test]
fn a_draft_has_an_address_that_stays_until_it_is_a_post() {
    let town = Town::new();
    let sent = town.ssh("wren", &["plan.md"], b"---\ndraft: true\n---\n# Plan\n\nOne.\n");
    let draft = address(&sent);
    assert!(town.page("wren", &draft).contains("One."));
    assert_eq!(address(&town.ssh("wren", &[], b"")), draft, "it is told again when asked");
    let again = town.ssh("wren", &["plan.md"], b"---\ndraft: true\n---\n# Plan\n\nTwo.\n");
    assert_eq!(address(&again), draft);
    assert!(town.page("wren", &draft).contains("Two."));
    assert!(!town.has("wren", "/plan/") && !town.page("wren", "/").contains("Plan"));
    assert!(town.ssh("wren", &["plan.md"], b"# Plan\n\nThree.\n").ok());
    assert!(town.has("wren", "/plan/") && !town.has("wren", &draft), "who had the address has it no more");
}

#[test]
fn a_draft_that_is_renamed_is_said_to_have_another_address() {
    let town = Town::new();
    let old = address(&town.ssh("wren", &["plan.md"], b"---\ndraft: true\n---\n# Plan\n"));
    let moved = town.ssh("wren", &["mv", "plan.md", "later.md"], b"");
    assert_ne!(address(&moved), old, "{}", moved.err);
    assert!(moved.err.contains("its secret address is new") && !moved.err.contains("aliases"), "{}", moved.err);
}

/// Two tools that each put a mark before a file must not hide what its writer says at its top.
#[test]
fn a_draft_behind_two_byte_order_marks_is_a_draft() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let sent = town.ssh("wren", &["plan.md"], "\u{feff}\u{feff}---\ndraft: true\n---\nNot yet.\n".as_bytes());
    assert!(sent.ok() && sent.err.contains("draft"), "{}", sent.err);
    assert!(town.has("wren", "/hi/") && !town.has("wren", "/plan/"));
}
