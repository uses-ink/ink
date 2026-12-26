//! Pushes with the git of this machine.

use std::os::unix::fs::symlink;
use std::path::Path;

use rand::distr::Alphanumeric;
use rand::{RngExt as _, SeedableRng as _};

use crate::blog::{SITE, blog, commit, made, push, refused, taken, within};
use crate::soon::soon;
use crate::town::Town;

#[test]
fn a_push_is_the_site_and_the_next_one_changes_it() {
    let town = blog(&[("notes/a.md", "One.\n"), ("notes/deep/b.md", "Two.\n")]);
    let first = push(&town, &["main"]);
    taken(&first);
    assert!(first.err.contains("http://wren.localhost/") && first.err.contains("main -> main"), "{}", first.err);
    assert!(town.page("wren", "/notes/a/").contains("One."));
    let same = push(&town, &["main"]);
    assert!(same.ok() && same.err.contains("up-to-date"), "{}", same.err);
    // What came another way is not git's to delete.
    assert!(town.ssh("wren", &["notes/deep/mine.md"], b"Mine.\n").ok());
    std::fs::remove_dir_all(Path::new(town.root()).join("blog/notes")).unwrap();
    commit(&town, &[("hi.md", "Hello.\n")]);
    taken(&push(&town, &["main"]));
    let names: Vec<_> = town.folder("wren").into_keys().collect();
    assert_eq!(names, ["hi.md", "notes", "notes/deep", "notes/deep/mine.md"]);
    assert!(town.page("wren", "/hi/").contains("Hello."));
    assert!(!town.has("wren", "/notes/a/"));
}

#[test]
fn a_history_written_anew_is_pushed_with_force() {
    let town = blog(&[("a.md", "One.\n")]);
    taken(&push(&town, &["main"]));
    made(&town, &["commit", "-q", "--amend", "-m", "again"]);
    commit(&town, &[("a.md", "Two.\n")]);
    refused(&push(&town, &["main"]), "rejected");
    taken(&push(&town, &["--force", "main"]));
    assert!(town.page("wren", "/a/").contains("Two."));
}

#[test]
fn ink_keeps_one_branch() {
    let town = blog(&[]);
    refused(&push(&town, &["main:draft"]), "ink keeps main only: git push <remote> draft:main");
    made(&town, &["tag", "v1"]);
    refused(&push(&town, &["v1"]), "(ink keeps main only)");
    assert_eq!(town.sent("wren"), [""; 0]);
    let both = push(&town, &["main", "main:draft"]);
    refused(&both, "main -> main");
    assert!(town.has("wren", "/hi/"), "{}", both.err);
    made(&town, &["tag", "-am", "note", "v2"]);
    refused(&push(&town, &["--force", "v2:refs/heads/main"]), "main must be a commit, and this is a tag");
}

#[test]
fn a_push_that_does_not_build_can_be_pushed_again() {
    let town = blog(&[]);
    taken(&push(&town, &["main"]));
    commit(&town, &[("_ink.toml", "title = \n"), ("hi.md", "Hello.\n")]);
    let broken = push(&town, &["main"]);
    refused(&broken, "the site could not be built, and is as it was");
    assert!(broken.err.contains("line 1 of _ink.toml is wrong"), "{}", broken.err);
    assert!(town.page("wren", "/hi/").contains("Hi."));
    refused(&push(&town, &["main"]), "the site could not be built");
    commit(&town, &[("_ink.toml", "title = \"wren\"\n")]);
    taken(&push(&town, &["main"]));
    assert!(town.page("wren", "/hi/").contains("Hello."));
}

#[test]
fn a_push_that_lost_a_file_can_be_pushed_again() {
    let town = blog(&[("a.md", "One.\n")]);
    assert!(town.ssh("wren", &["a.md/mine.md"], b"Mine.\n").ok());
    refused(&push(&town, &["main"]), "not all of it could be kept");
    assert!(town.has("wren", "/hi/"));
    assert!(town.sftp("wren", "rm a.md/mine.md\nrmdir a.md\n").ok());
    taken(&push(&town, &["main"]));
    assert!(town.page("wren", "/a/").contains("One."));
}

#[test]
fn main_can_be_forgotten_and_the_site_stays() {
    let town = blog(&[]);
    taken(&push(&town, &["main"]));
    taken(&push(&town, &[":main"]));
    assert_eq!(town.sent("wren"), ["hi.md"]);
    assert!(town.has("wren", "/hi/"));
    let again = push(&town, &["main"]);
    taken(&again);
    assert!(again.err.contains("[new branch]"), "main was not forgotten: {}", again.err);
}

#[test]
fn what_is_not_kept_is_said_and_the_rest_is() {
    let pointer = "version https://git-lfs.github.com/spec/v1\noid sha256:0\nsize 9\n";
    let town = blog(&[("_big.txt", &"x".repeat(100_001)), ("back\\slash.md", "x"), ("_photo.txt", pointer)]);
    symlink("hi.md", Path::new(town.root()).join("blog/link.md")).unwrap();
    made(&town, &["init", "-q", "other"]);
    made(&town, &["-C", "other", "commit", "-qm", "one", "--allow-empty"]);
    commit(&town, &[]);
    let sent = push(&town, &["main"]);
    taken(&sent);
    for said in [
        "_big.txt is larger than the",
        "slash.md: the path holds a backslash",
        "_photo.txt is kept by Git LFS",
        "link.md is a link",
        "other is another repository",
        "http://wren.localhost",
    ] {
        assert!(sent.err.contains(said), "{said}: {}", sent.err);
    }
    assert_eq!(town.sent("wren"), ["hi.md"]);
}

#[test]
fn what_does_not_fit_is_refused_whole() {
    let many: Vec<_> = (0..60).map(|at| format!("{at}.md")).collect();
    let town = blog(&many.iter().map(|name| (name.as_str(), "x")).collect::<Vec<_>>());
    refused(&push(&town, &["main"]), "more than the 50 files and folders");
    assert_eq!(town.sent("wren"), [""; 0]);
    let left = town.temp.path().join("ink/scratch/builds/wren/incoming");
    soon("what was refused is on the disk still", || !left.exists());
}

#[test]
fn a_history_that_grows_too_large_can_be_started_over() {
    let town = blog(&[]);
    // Nothing compresses it, so each push takes about as much as the file.
    let noise = |seed| -> String {
        rand::rngs::StdRng::seed_from_u64(seed).sample_iter(Alphanumeric).take(90_000).map(char::from).collect()
    };
    let mut pushes = (1..9).map(|seed| {
        commit(&town, &[("_noise.txt", &noise(seed))]);
        push(&town, &["main"])
    });
    let full = pushes.find(|push| !push.ok()).unwrap();
    refused(&full, "all you pushed so far would take more than");
    taken(&push(&town, &[":main"]));
    assert_eq!(town.sent("wren").len(), 2);
}

#[test]
fn a_push_is_refused_while_the_disk_is_full() {
    let town = within(Town::with(|host| host.room.spare = u64::MAX), &[]);
    refused(&push(&town, &["main"]), "out of disk space, which is not your doing");
    assert_eq!(town.sent("wren"), [""; 0]);
}

#[test]
fn a_shallow_clone_can_push() {
    let town = blog(&[("a.md", "One.\n")]);
    commit(&town, &[("a.md", "Two.\n")]);
    let from = format!("file://{}/blog", town.root());
    made(&town, &["clone", "-q", "--depth=1", &from, "../clone"]);
    let sent = town.git("clone", &["push", SITE, "main"]);
    taken(&sent);
    assert!(town.page("wren", "/a/").contains("Two."));
}

#[test]
fn git_can_read_what_ink_keeps() {
    let town = blog(&[]);
    taken(&push(&town, &["main"]));
    commit(&town, &[("a.md", "One.\n")]);
    taken(&push(&town, &["main"]));
    let kept = town.repo("wren");
    let checked = town.git("blog", &["--git-dir", &kept, "fsck", "--strict"]);
    assert!(checked.ok(), "{}{}", checked.out, checked.err);
    let (theirs, ours) =
        (town.git("blog", &["--git-dir", &kept, "rev-parse", "HEAD"]), town.git("blog", &["rev-parse", "HEAD"]));
    assert_eq!(theirs.out, ours.out, "{}", theirs.err);
}

#[test]
fn what_a_site_holds_is_not_fetched() {
    let town = blog(&[]);
    refused(&town.git("blog", &["fetch", SITE]), "sends none back");
    refused(&town.git("blog", &["push", "127.0.0.1:/notes", "main"]), "push to / and no folder");
}

#[test]
fn a_push_far_too_large_is_told_why() {
    let noise: String =
        rand::rngs::StdRng::seed_from_u64(1).sample_iter(Alphanumeric).take(6 << 20).map(char::from).collect();
    let town = blog(&[("_noise.txt", &noise)]);
    refused(&push(&town, &["main"]), "all you pushed so far would take more than");
}
