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
