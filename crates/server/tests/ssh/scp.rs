//! Uploads with scp, as it is and as it was before OpenSSH 9.

use std::fs::File;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use crate::town::Town;

#[test]
fn scp_sends_a_folder_and_shows_the_report() {
    let town = Town::new();
    town.write("blog/2026-12-18-canal.md", "# The canal\n\nSee [gears](geers.md).\n");
    town.write("blog/notes/gears.md", "Teeth.\n");
    let done = town.scp("wren", &["-r", "blog/."], "/");
    assert_eq!(done.code, 0, "{}", done.err);
    assert!(done.err.contains("2026-12-18-canal.md  post  /canal/"), "{}", done.err);
    assert!(done.err.contains("warning[ink.link.missing]"), "{}", done.err);
    assert!(town.page("wren", "/notes/gears/").contains("Teeth."));
    town.write("blog/notes/gears.md", "More teeth.\n");
    let again = town.scp("wren", &["-r", "blog/."], "/");
    assert_eq!(again.code, 0, "{}", again.err);
    assert!(again.err.contains("~ notes/gears.md  page  /notes/gears/\n\n1 changed, 1 as before\n"), "{}", again.err);
}

#[test]
fn an_old_scp_sends_files_and_folders_too() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    town.write("blog/my notes/gears.md", "Teeth.\n");
    town.write("blog/my notes/none.md", "");
    let folder = town.scp("wren", &["-O", "-r", "-p", "blog"], "/");
    assert_eq!(folder.code, 0, "{}", folder.err);
    assert!(folder.err.contains("blog/hi.md") && folder.err.contains("3 pages"), "{}", folder.err);
    assert!(town.page("wren", "/blog/my-notes/gears/").contains("Teeth."));
    let renamed = town.scp("wren", &["-O", "blog/hi.md"], "'her own.md'");
    assert_eq!(renamed.code, 0, "{}", renamed.err);
    assert!(town.page("wren", "/her-own/").contains("Hi."));
    let inside = town.scp("wren", &["-O", "blog/hi.md", "blog/my notes/gears.md"], "new/deep");
    assert_eq!(inside.code, 0, "{}", inside.err);
    assert!(town.has("wren", "/new/deep/hi/") && town.has("wren", "/new/deep/gears/"));
}

#[test]
fn an_old_scp_gets_everything_back() {
    let town = Town::new();
    town.write("blog/hi.md", "Hi.\n");
    town.write("blog/my notes/gears.md", &"Teeth.\n".repeat(10_000));
    town.write("blog/my notes/none.md", "");
    std::fs::create_dir(town.temp.path().join("blog/empty")).unwrap();
    let long_ago = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    let changed = |path: &Path| std::fs::metadata(path).unwrap().modified().unwrap();
    let home = town.temp.path().join("blog/hi.md");
    File::options().write(true).open(&home).unwrap().set_modified(long_ago).unwrap();
    let sent = town.scp("wren", &["-O", "-r", "-p", "blog"], "/");
    assert_eq!(sent.code, 0, "{}", sent.err);
    let fetch = |words: &[&str]| {
        let done = town.client("scp", "wren").arg("-O").args(words).output().unwrap();
        (done.status.code(), String::from_utf8_lossy(&done.stderr).into_owned())
    };
    let done = fetch(&["-r", "-p", "127.0.0.1:/", "copy"]);
    assert_eq!(done.0, Some(0), "{}", done.1);
    for name in ["hi.md", "my notes/gears.md", "my notes/none.md"] {
        assert_eq!(town.read(&format!("copy/blog/{name}")), town.read(&format!("blog/{name}")), "{name}");
    }
    assert!(town.temp.path().join("copy/blog/empty").is_dir());
    let there = town.layout.folder(&"wren".parse().unwrap()).join("blog/hi.md");
    assert_eq!(changed(there.as_std_path()), long_ago);
    assert_eq!(changed(&town.temp.path().join("copy/blog/hi.md")), long_ago);
    let one = fetch(&["127.0.0.1:blog/hi.md", "got.md"]);
    assert_eq!((one.0, town.read("got.md").as_str()), (Some(0), "Hi.\n"), "{}", one.1);
    let folder = fetch(&["127.0.0.1:blog", "127.0.0.1:gone.md", "127.0.0.1:blog/hi.md", "copy"]);
    assert_eq!(folder.0, Some(1), "{}", folder.1);
    assert!(folder.1.contains("blog is a folder: scp -r fetches it"), "{}", folder.1);
    assert!(folder.1.contains("gone.md is not there"), "{}", folder.1);
    assert_eq!(town.read("copy/hi.md"), "Hi.\n");
    std::fs::create_dir(town.temp.path().join("some")).unwrap();
    let some = fetch(&["127.0.0.1:blog/my\\ notes/*.md", "some"]);
    assert_eq!((some.0, town.read("some/gears.md").len()), (Some(0), 70_000), "{}", some.1);
    assert!(town.temp.path().join("some/none.md").is_file());
    let none = fetch(&["127.0.0.1:blog/*.png", "some"]);
    assert_eq!(none.0, Some(1), "{}", none.1);
    assert!(none.1.contains("*.png is not there"), "{}", none.1);
}

#[test]
fn whoever_has_all_the_files_open_they_may_is_told_so() {
    let town = Town::with(|host| host.share.open = 0);
    town.put("wren", "hi.md", "Hi.\n");
    for (command, sent) in [("cat hi.md", &b""[..]), ("scp -f hi.md", b"\0\0\0"), ("new.md", b"New.\n")] {
        let done = town.ssh("wren", &[command], sent);
        assert!(
            done.code == 1 && done.err.contains("too many of your files are open at once"),
            "{command}: {}",
            done.err
        );
    }
}

#[test]
fn an_scp_whose_only_file_is_not_on_the_site_fails() {
    let town = Town::new();
    for how in [&["bad.md"][..], &["-O", "worse.md"]] {
        town.write(how[how.len() - 1], "---\ntitle: a: b: c\n---\n\nHi.\n");
        let sent = town.scp("wren", how, "/");
        assert_eq!(sent.code, 1, "{how:?} {}", sent.err);
    }
}

#[test]
fn an_old_scp_is_told_what_is_refused_and_the_rest_goes_on() {
    let town = Town::new();
    town.write("blog/big.md", &"x".repeat(200_000));
    town.write("blog/ok.md", "Fine.\n");
    town.write("blog/a\\b.md", "x");
    let sent = town.scp("wren", &["-O", "-r", "blog"], "/");
    assert_eq!(sent.code, 1, "{}", sent.err);
    assert!(sent.err.contains("blog/big.md is larger than"), "{}", sent.err);
    assert!(sent.err.contains("holds a backslash"), "{}", sent.err);
    assert!(town.page("wren", "/blog/ok/").contains("Fine."));
    let over = town.scp("wren", &["-O", "-r", "blog"], "/blog/ok.md");
    assert!(over.code == 1 && over.err.contains("is already there"), "{}", over.err);
}

#[test]
fn sftp_edits_what_is_there() {
    let town = Town::new();
    town.write("a.md", "One.\n");
    let first = town.sftp("wren", "mkdir notes\nput a.md notes/a.md\nput a.md\nrename a.md b.md\nls -l\nls notes\n");
    assert_eq!(first.code, 0, "{}", first.err);
    assert!(first.out.contains("b.md") && first.out.contains("notes/a.md"), "{}", first.out);
    assert!(town.page("wren", "/b/").contains("One."));
    let full = town.sftp("wren", "rmdir notes\n");
    assert!(full.err.contains("notes is not empty"), "{}", full.err);
    let second = town.sftp("wren", "get notes/a.md got.md\nrm b.md\nrm notes/a.md\nrmdir notes\n");
    assert_eq!(second.code, 0, "{}", second.err);
    assert_eq!(town.read("got.md"), "One.\n");
    assert!(second.err.contains("b.md        removed\n"), "{}", second.err);
    assert!(!town.has("wren", "/b/"));
    assert_eq!(town.sftp("wren", "get gone.md\n").code, 1);
}
