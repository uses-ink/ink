//! What no git packs, read by the half that runs in a process of its own.

#![cfg(test)]

#[path = "hostile/pack.rs"]
mod pack;

use gix_hash::ObjectId;
use gix_object::Kind;
use pack::{Pack, read};
use proptest::prelude::*;

/// One file, in one folder.
fn right() -> (Pack, ObjectId) {
    let mut pack = Pack::default();
    let file = pack.add(Kind::Blob, b"Hi.\n");
    let folder = pack.tree(&[("100644", "hi.md", file)]);
    let top = pack.tree(&[("40000", "notes", folder)]);
    let tip = pack.commit(top);
    (pack, tip)
}

#[test]
fn a_pack_is_read_into_steps() {
    let (pack, tip) = right();
    assert_eq!(read(&pack.end(), tip), "\"whole\"\n{\"file\":{\"name\":\"notes/hi.md\",\"bytes\":4}}\nHi.\n\"end\"\n");
}

#[test]
fn as_much_as_may_be_is_read() {
    let mut pack = Pack::default();
    let full = pack.add(Kind::Blob, &[b'x'; 1000]);
    let over = pack.add(Kind::Blob, &[b'x'; 1001]);
    let names: Vec<_> = (10..60).map(|at| at.to_string()).collect();
    let entries: Vec<_> = names.iter().map(|name| ("100644", name.as_str(), full)).collect();
    let top = pack.tree(&entries);
    let tip = pack.commit(top);
    assert_eq!(read(&pack.end(), tip).matches("{\"file\"").count(), 50);
    let top = pack.tree(&[("100644", "a.md", full), ("100644", "b.md", over)]);
    let tip = pack.commit(top);
    let said = read(&pack.end(), tip);
    assert!(said.contains("{\"file\":{\"name\":\"a.md\"") && said.contains("{\"left\":{\"name\":\"b.md\""), "{said}");
}

#[test]
fn what_is_not_a_whole_commit_is_refused() {
    let none = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    let refused = |pack: &Pack, tip, why: &str| {
        let said = read(&pack.end(), tip);
        assert!(said.contains("{\"refused\"") && !said.contains("{\"file\"") && said.contains(why), "{why}: {said}");
    };
    refused(&right().0, none, "missing");
    let lost = |mode, name| {
        let mut pack = Pack::default();
        let top = pack.tree(&[(mode, name, none)]);
        let tip = pack.commit(top);
        (pack, tip)
    };
    for (mode, name) in [("100644", "a.md"), ("40000", "a")] {
        let (pack, tip) = lost(mode, name);
        refused(&pack, tip, "missing");
    }
    let mut pack = Pack::default();
    let file = pack.add(Kind::Blob, b"Hi.\n");
    refused(&pack, file, "kind");
    let top = pack.tree(&[("40000", "a", file)]);
    let tip = pack.commit(top);
    refused(&pack, tip, "broken");
    // The file that is right comes first, and is not said either: a push is refused whole.
    let mixed = pack.tree(&[("100644", "a.md", file), ("100644", "b.md", top)]);
    let tip = pack.commit(mixed);
    refused(&pack, tip, "broken");
    let bent = pack.add(Kind::Tree, b"100644 a.md\0short");
    let tip = pack.commit(bent);
    refused(&pack, tip, "broken");
    let mut long = Pack::default();
    let file = long.lies(Kind::Blob, b"Hi.\n", 1 << 40);
    refused(&long, file, "pack");
    let many = Pack { count: u32::MAX, ..right().0 };
    refused(&many, none, "pack");
}

#[test]
fn a_file_that_is_a_change_of_itself_is_a_fault_of_the_push() {
    let mut pack = Pack::default();
    let file = pack.add(Kind::Blob, b"Hi.\n");
    pack.itself(file, b"Hi.\n");
    let top = pack.tree(&[("100644", "a.md", file)]);
    let tip = pack.commit(top);
    let said = read(&pack.end(), tip);
    assert!(said.contains("{\"refused\"") && said.contains("pack") && !said.contains("{\"file\""), "{said}");
}

/// Git writes a name down once, however many files are in a folder of that name.
#[test]
fn a_name_longer_than_any_that_opens_is_cut_and_its_file_left() {
    let mut pack = Pack::default();
    let file = pack.add(Kind::Blob, b"Hi.\n");
    let long = "a".repeat(5000);
    let inside = pack.tree(&[("100644", "b.md", file)]);
    let top = pack.tree(&[("40000", &long, inside), ("120000", &"\u{1}".repeat(5000), file), ("100644", "c.md", file)]);
    let tip = pack.commit(top);
    let said = read(&pack.end(), tip);
    let lines: Vec<_> = said.lines().collect();
    assert!(lines.iter().all(|line| line.len() < 8 * 4096), "a line is longer than the server listens to");
    assert!(lines[1].starts_with("{\"left\"") && lines[1].contains("\"long\""), "{}", lines[1]);
    assert_eq!(lines[2], format!("{{\"left\":{{\"name\":\"{}\",\"why\":\"long\"}}}}", &long[..4096]));
    assert_eq!(lines[3], "{\"file\":{\"name\":\"c.md\",\"bytes\":4}}");
}

/// Eight small trees that would come to more files than there are atoms in a glass of water.
#[test]
fn folders_that_hold_each_other_are_not_followed_for_ever() {
    let mut pack = Pack::default();
    let file = pack.add(Kind::Blob, b"");
    let names: Vec<_> = (10..99).map(|at| at.to_string()).collect();
    let mut tree = pack.tree(&names.iter().map(|name| ("100644", name.as_str(), file)).collect::<Vec<_>>());
    for _ in 0..12 {
        tree = pack.tree(&names.iter().map(|name| ("40000", name.as_str(), tree)).collect::<Vec<_>>());
    }
    let tip = pack.commit(tree);
    assert!(read(&pack.end(), tip).contains("{\"many\":{\"limit\":50}}"));
}

proptest! {
    #[test]
    fn a_pack_with_anything_wrong_is_refused(at in 0_usize..1000, bits in 1_u8.., cut in 0_usize..1000) {
        let (pack, tip) = right();
        let mut bytes = pack.end();
        let length = bytes.len();
        bytes[at % length] ^= bits;
        for said in [read(&bytes, tip), read(&pack.end()[..cut % length], tip)] {
            // A count flipped to none reads as a whole pack of nothing, and then the commit is missing.
            let refused = said.contains("{\"refused\"") && !said.contains("{\"file\"");
            prop_assert!(refused, "{}", said);
        }
    }
}
