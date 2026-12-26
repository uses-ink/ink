//! What a writer is told when ink cannot keep what they ask.

use super::Zone;
use crate::held::Held;
use crate::town::Town;

#[test]
fn a_domain_ink_cannot_keep_fails_and_does_not_blame_the_record() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert!(town.ssh("wren", &["domain", "add", "blog.example.com"], b"").ok());
    zone.point("blog.example.com", Some("wren.localhost"));
    // A file where the folder of served names goes: it cannot be written, whoever runs this.
    std::fs::write(town.layout().names(), "").unwrap();
    let said = town.ssh("wren", &["domain"], b"");
    assert!(!said.ok() && !said.out.contains("not there yet"), "{} {}{}", said.code, said.out, said.err);
}

#[test]
fn a_writer_who_asks_while_another_holds_the_books_is_told_to_try_again() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["domain", "add", "blog.example.com"], b"").ok());
    let other = Held::lock(&format!("{}/ink/domains.lock", town.root()));
    for words in [&["domain"][..], &["domain", "add", "b.example.com"], &["domain", "remove"]] {
        let said = town.ssh("wren", words, b"");
        assert!(!said.ok() && said.err.contains("try again"), "{words:?}: {} {}{}", said.code, said.out, said.err);
    }
    drop(other);
    assert!(town.ssh("wren", &["domain"], b"").ok());
}
