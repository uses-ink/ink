//! How a writer lets in another computer of theirs.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::Stdio;

use crate::town::{Done, Town};

/// Says from the computer of `who` that they are wren, lets wren answer the code they are told, and gives what each
/// of them saw.
pub fn pair(town: &Town, who: &str, answer: impl Fn(&str) -> Done) -> (String, Done) {
    let mut client = town.client("ssh", who);
    client.args(["-tt", "join@127.0.0.1"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut other = client.spawn().unwrap();
    let mut keys = other.stdin.take().unwrap();
    keys.write_all(b"wren\r").unwrap();
    let mut lines = BufReader::new(other.stdout.take().unwrap()).lines().map(Result::unwrap);
    let told = lines.find(|line| line.contains("keys add")).unwrap();
    let told = anstream::adapter::strip_str(&told).to_string();
    let answered = answer(told.split_whitespace().last().unwrap());
    let host = lines.find(|line| line.contains("computers left?")).unwrap();
    assert!(host.contains("write to hi@host.test"), "{host}");
    if !answered.ok() {
        // Another name, then away.
        keys.write_all(b"\r\x03").unwrap();
    }
    drop(keys);
    let rest = lines.collect::<Vec<_>>().concat();
    other.wait().unwrap();
    (rest, answered)
}

#[test]
fn another_computer_is_let_in_from_one_that_is() {
    let town = Town::new();
    let (seen, answered) = pair(&town, "laptop", |code| town.ssh("wren", &["keys", "add", code], b""));
    assert!(answered.ok(), "{}{}", answered.out, answered.err);
    insta::assert_snapshot!("keys-add", answered.out);
    assert!(seen.contains("this computer is in too"), "{seen}");
    let before = town.ssh("wren", &["keys"], b"").out;
    assert!(before.contains("not here yet"), "{before}");
    assert!(town.ssh("laptop", &["hi.md"], b"Hi.\n").ok());
    assert!(town.has("wren", "/hi/"));
    insta::assert_snapshot!("keys", town.ssh("wren", &["keys"], b"").out);
    let (_, full) = pair(&town, "tablet", |code| town.ssh("wren", &["keys", "add", code], b""));
    assert!(!full.ok() && full.err.contains("computers at most"), "{}", full.err);
}

#[test]
fn a_computer_is_named_and_removed_by_its_name() {
    let town = Town::new();
    let keys = |who: &str, words: &[&str]| town.ssh(who, &[&["keys"], words].concat(), b"");
    let (_, answered) = pair(&town, "laptop", |code| keys("wren", &["add", code, "Laptop"]));
    assert!(answered.ok() && answered.out.contains("laptop is in"), "{}{}", answered.out, answered.err);
    let refused = |done: Done, why: &str| assert!(!done.ok() && done.err.contains(why), "{why}: {}", done.err);
    refused(keys("wren", &["name", "laptop"]), "another computer of yours is called laptop");
    let named = keys("wren", &["name", "desk"]);
    assert!(named.ok() && named.out.contains("computer-1 is desk now"), "{}{}", named.out, named.err);
    assert!(keys("wren", &["name", "desk", "desk"]).ok(), "it may keep its name");
    refused(keys("laptop", &["remove", "laptop"]), "the computer you are on");
    refused(keys("laptop", &["remove", "dsk"]), "you have no computer dsk, did you mean desk?");
    refused(
        keys("laptop", &["remove", "SHA256:8Z5J4eaTX7/pTbBpaIFU9fwbibkFSbTNrOApOTJcQLg"]),
        "you have no computer SHA",
    );
    refused(keys("laptop", &["name", "my", "laptop"]), "a computer's name is one word, like my-laptop");
    refused(keys("laptop", &["remove"]), "which computer? like keys remove computer-2");
    refused(keys("laptop", &["name"]), "what is it to be called?");
    let out = keys("laptop", &["remove", "desk"]);
    assert!(out.ok(), "{}{}", out.out, out.err);
    insta::assert_snapshot!("keys-remove", out.out);
    assert!(!town.ssh("wren", &["hi.md"], b"Again.\n").ok(), "it is out");
    let list = keys("laptop", &[]).out;
    assert!(list.contains("laptop") && !list.contains("desk") && !list.contains("remove"), "{list}");
}

#[test]
fn how_a_computer_is_let_in_is_told_and_a_mistyped_wish_leads_there() {
    let town = Town::new();
    let how = town.ssh("wren", &["keys", "add"], b"").out;
    insta::assert_snapshot!("keys-how", how.replace(crate::device::told(&how), "7k2mp-9xqdr"));
    for (words, why) in [
        (&["keys", "drop"][..], "keys takes add, name or remove after it, or nothing"),
        (&["keys", "add", "tidy"], "the code the other computer shows is"),
        (&["keys", "name", "my_laptop"], "a name has only the letters a to z"),
    ] {
        let done = town.ssh("wren", words, b"");
        assert!(!done.ok() && done.err.contains(why) && done.err.contains("all you can do"), "{}", done.err);
    }
}

#[test]
fn nobody_lets_in_a_computer_for_someone_else() {
    let town = Town::new();
    town.admit("mira", "mira");
    let (_, answered) = pair(&town, "robin", |code| town.ssh("mira", &["key", "add", code], b""));
    assert!(!answered.ok() && answered.err.contains("no computer waits for you"), "{}", answered.err);
    assert!(!town.ssh("robin", &["hi.md"], b"Hi.\n").ok());
}
