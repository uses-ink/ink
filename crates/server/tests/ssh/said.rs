//! What is said in words, for who does not see or cannot show the signs.

use crate::rsync::fine;
use crate::town::Town;

#[test]
fn a_sum_counts_new_and_changed_files_apart() {
    let town = Town::new();
    town.write("blog/a.md", "One.\n");
    town.write("blog/b.md", "Two.\n");
    fine(&town.rsync("wren", &["-r", "blog/"], "/"));
    town.write("blog/a.md", "Other.\n");
    town.write("blog/c.md", "Three.\n");
    let sent = town.rsync("wren", &["-r", "--checksum", "blog/"], "/");
    assert!(sent.err.contains("1 new, 1 changed, 1 as before"), "{}", sent.err);
}

#[test]
fn a_dumb_terminal_gets_warnings_in_plain_letters() {
    let town = Town::new();
    town.ssh("wren", &["hi.md"], b"See [it](gone.md).\n");
    let status = |term: &str| {
        let mut client = town.client("ssh", "wren");
        client.args(["-tt", "127.0.0.1", "status"]).env("TERM", term);
        Town::feed(client, b"").out
    };
    let drawn = ['\u{256d}', '\u{25b8}', '\u{2502}', '\u{2501}', '\u{2570}', '\u{2500}'];
    let fine = status("xterm-256color");
    assert!(fine.contains(drawn), "{fine}");
    let dumb = status("dumb");
    assert!(dumb.contains("gone.md is not in the folder") && !dumb.contains(drawn), "{dumb}");
}

#[test]
fn a_dumb_terminal_gets_the_signs_in_plain_letters() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let signs = ['\u{203a}', '\u{2713}', '\u{d7}', '\u{2026}'];
    let mut client = town.client("ssh", "robin");
    client.args(["-tt", "join@127.0.0.1"]).env("TERM", "dumb");
    let joined = Town::feed(client, format!("robin\rone-two-three-four\r{invite}\r").as_bytes()).out;
    assert!(joined.contains("robin.localhost") && !joined.contains(signs), "{joined}");
    let mut client = town.client("ssh", "robin");
    client.args(["-tt", "127.0.0.1", "keys"]).env("TERM", "dumb");
    let keys = Town::feed(client, b"").out;
    assert!(keys.contains("...") && !keys.contains(signs), "{keys}");
}

#[test]
fn a_dumb_terminal_gets_a_writers_names_as_they_are() {
    let town = Town::new();
    let name = "4\u{d7}4\u{2026} \u{2713}.md";
    town.write(&format!("blog/{name}"), "One.\n");
    let sent = town.rsync("wren", &["-r", "blog/"], "/");
    assert!(sent.ok(), "{}", sent.err);
    for command in ["history", "ls"] {
        let mut client = town.client("ssh", "wren");
        client.args(["-tt", "127.0.0.1", command]).env("TERM", "dumb");
        let said = Town::feed(client, b"").out;
        assert!(said.contains(name), "{command}: {said}");
    }
}
