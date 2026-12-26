//! rsync and git as the first thing a device does with a one-time word.

use std::ffi::OsStr;
use std::process::Command;

use crate::device::{client, word};
use crate::town::Town;

#[test]
fn rsync_brings_a_new_key_in_by_the_word() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    let ssh = client(&town, "ssh", "job", &word(&town, "wren"));
    let carrier: Vec<_> = std::iter::once(ssh.get_program()).chain(ssh.get_args()).collect();
    let mut rsync = Command::new("rsync");
    rsync.arg("-e").arg(carrier.join(OsStr::new(" "))).args(["-r", "blog/", "127.0.0.1:/"]);
    rsync.current_dir(town.temp.path()).env_remove("SSH_AUTH_SOCK");
    let done = Town::feed(rsync, b"");
    assert!(done.ok(), "{}{}", done.out, done.err);
    assert!(town.has("wren", "/hi/"));
}

#[test]
fn git_brings_a_new_key_in_by_the_word() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    let to = format!("{}@127.0.0.1:/", word(&town, "wren"));
    for words in [&["init", "-q"][..], &["add", "."], &["commit", "-qm", "one"], &["push", &to, "main"]] {
        let done = town.git_by("job", "blog", words);
        assert!(done.ok(), "{words:?}: {}{}", done.out, done.err);
    }
    assert!(town.has("wren", "/hi/"));
}
