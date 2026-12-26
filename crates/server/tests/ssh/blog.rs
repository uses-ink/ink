//! A repository to push, and what comes of it.

use crate::town::{Done, Town};

/// Where every push goes; ssh ignores a user it does not need.
pub const SITE: &str = "127.0.0.1:/";

/// A repository in `blog/` with these files in its first commit.
pub fn blog(files: &[(&str, &str)]) -> Town {
    within(Town::new(), files)
}

/// The same, to push to this town.
pub fn within(town: Town, files: &[(&str, &str)]) -> Town {
    town.write("blog/hi.md", "Hi.\n");
    made(&town, &["init", "-q"]);
    commit(&town, files);
    town
}

pub fn made(town: &Town, words: &[&str]) {
    let done = town.git("blog", words);
    assert!(done.ok(), "{words:?}: {}{}", done.out, done.err);
}

pub fn commit(town: &Town, files: &[(&str, &str)]) {
    for (name, text) in files {
        town.write(&format!("blog/{name}"), text);
    }
    made(town, &["add", "-A"]);
    made(town, &["commit", "-qm", "more", "--allow-empty"]);
}

pub fn push(town: &Town, words: &[&str]) -> Done {
    town.git("blog", &[&["push", SITE], words].concat())
}

pub fn taken(done: &Done) {
    assert!(done.ok(), "{}", done.err);
}

pub fn refused(done: &Done, says: &str) {
    assert!(!done.ok() && done.err.contains(says), "{says}: {}", done.err);
}
