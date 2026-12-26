//! The server as a writer meets it: the `ssh`, `scp`, `sftp` and `rsync` of this machine against a server in this process,
//! building with the real `ink`.

#![cfg(test)]

#[path = "ssh/ahead.rs"]
mod ahead;
#[path = "ssh/answers.rs"]
mod answers;
#[path = "ssh/blog.rs"]
mod blog;
#[path = "ssh/caller.rs"]
mod caller;
#[path = "ssh/client.rs"]
mod client;
#[path = "ssh/closed.rs"]
mod closed;
#[path = "ssh/domain.rs"]
mod domain;
#[path = "ssh/drafts.rs"]
mod drafts;
#[path = "ssh/ended.rs"]
mod ended;
#[path = "ssh/fixes.rs"]
mod fixes;
#[path = "ssh/folder.rs"]
mod folder;
#[path = "ssh/full.rs"]
mod full;
#[path = "ssh/github.rs"]
mod github;
#[path = "ssh/given.rs"]
mod given;
#[path = "ssh/held.rs"]
mod held;
#[path = "ssh/help.rs"]
mod help;
#[path = "ssh/host.rs"]
mod host;
#[path = "ssh/join.rs"]
mod join;
#[path = "ssh/leave.rs"]
mod leave;
#[path = "ssh/limits.rs"]
mod limits;
#[path = "ssh/lost.rs"]
mod lost;
#[path = "ssh/mirror.rs"]
mod mirror;
#[path = "ssh/named.rs"]
mod named;
#[path = "ssh/old.rs"]
mod old;
#[path = "ssh/older.rs"]
mod older;
#[path = "ssh/pair.rs"]
mod pair;
#[path = "ssh/pasted.rs"]
mod pasted;
#[path = "ssh/photos.rs"]
mod photos;
#[path = "ssh/push.rs"]
mod push;
#[path = "ssh/removed.rs"]
mod removed;
#[path = "ssh/rest.rs"]
mod rest;
#[path = "ssh/room.rs"]
mod room;
#[path = "ssh/rsync.rs"]
mod rsync;
#[path = "ssh/scp.rs"]
mod scp;
#[path = "ssh/seat.rs"]
mod seat;
#[path = "ssh/sftp.rs"]
mod sftp;
#[path = "ssh/share.rs"]
mod share;
#[path = "ssh/signed.rs"]
mod signed;
#[path = "ssh/slow.rs"]
mod slow;
#[path = "replies/soon.rs"]
mod soon;
#[path = "ssh/stats.rs"]
mod stats;
#[path = "ssh/stop.rs"]
mod stop;
#[path = "ssh/stopped.rs"]
mod stopped;
#[path = "ssh/takeover.rs"]
mod takeover;
#[path = "ssh/told.rs"]
mod told;
#[path = "ssh/town.rs"]
mod town;
#[path = "ssh/undo.rs"]
mod undo;
#[path = "ssh/undone.rs"]
mod undone;
#[path = "ssh/unkept.rs"]
mod unkept;
#[path = "ssh/unread.rs"]
mod unread;
#[path = "ssh/version.rs"]
mod version;
#[path = "ssh/visit.rs"]
mod visit;
#[path = "ssh/widths.rs"]
mod widths;

use town::Town;

#[test]
fn a_file_from_a_pipe_is_a_page() {
    let town = Town::new();
    let done = town.ssh("wren", &["hi.md"], b"# Hello\n\nFrom a pipe.\n");
    assert_eq!((done.code, done.out.as_str()), (0, ""), "{}", done.err);
    assert!(done.err.starts_with("  hi.md  page  /hi/\n\nhi.md has no date, so it is a page"), "{}", done.err);
    assert!(done.err.contains("makes it a post\n\n1 page\nhttp://wren.localhost/hi/ in "), "{}", done.err);
    let page = town.page("wren", "/hi/");
    assert!(page.contains("From a pipe.") && page.contains("made with <strong>ink<"), "{page}");
    let again = town.ssh("wren", &["/notes/my", "second.md"], b"Two.\n");
    assert!(
        again.err.starts_with("+ notes/my second.md  page  /notes/my-second/\n\n1 page, 1 as before\n"),
        "{}",
        again.err
    );
    let status = town.ssh("wren", &[], b"");
    insta::assert_snapshot!("status", status.out);
    insta::assert_snapshot!("status-empty", Town::new().ssh("wren", &[], b"").out);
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

#[test]
fn a_file_too_large_is_refused_and_says_why() {
    let town = Town::new();
    let big = "x".repeat(200_000);
    town.write("big.md", &big);
    town.write("ok.md", "Fine.\n");
    let sent = town.scp("wren", &["big.md", "ok.md"], "/");
    assert_ne!(sent.code, 0);
    assert!(sent.err.contains("big.md is larger than"), "{}", sent.err);
    assert!(town.page("wren", "/ok/").contains("Fine."));
    assert!(!town.has("wren", "/big/"));
    let piped = town.ssh("wren", &["big.md"], big.as_bytes());
    assert_eq!(piped.code, 1);
    assert!(piped.err.contains("big.md is larger than"), "{}", piped.err);
}

#[test]
fn a_site_that_does_not_build_leaves_the_last_one() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"One.\n").ok());
    let done = town.ssh("wren", &["_ink.toml"], b"title = \n");
    assert_eq!(done.code, 1);
    assert!(done.err.contains("site.settings") && done.err.ends_with("your site is as it was\n"), "{}", done.err);
    assert!(!done.err.contains(town.root()), "a path of the server got out: {}", done.err);
    assert!(town.page("wren", "/hi/").contains("One."));
}

#[test]
fn what_is_not_done_says_so() {
    let town = Town::new();
    for (command, says) in [
        ("rsync -r . /", "run rsync on your own computer"),
        ("git-receive-pack x", "push to / and no folder"),
        ("git-upload-pack /", "sends none back"),
        ("git-lfs-authenticate / upload", "no files for Git LFS"),
        ("notes/", "name a file"),
    ] {
        let done = town.ssh("wren", &[command], b"");
        assert!(done.code != 0 && done.err.contains(says), "{command}: {}", done.err);
    }
    let empty = town.ssh("wren", &["hi.md"], b"");
    assert_eq!((empty.code, empty.err.as_str()), (1, "\u{d7} nothing came in, so hi.md is as it was\n"));
}

#[test]
fn writers_do_not_see_one_another() {
    let town = Town::new();
    town.admit("heron", "heron");
    assert!(town.ssh("wren", &["../heron/hi.md"], b"Mine.\n").ok());
    assert!(town.page("wren", "/heron/hi/").contains("Mine."));
    assert_eq!(town.sftp("heron", "ls\n").out.trim(), "sftp> ls");
}
