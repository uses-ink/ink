//! The server as a writer meets it: the `ssh`, `scp`, `sftp` and `rsync` of this machine against a server in this process,
//! building with the real `ink`.

#![cfg(test)]

#[path = "ssh/ahead.rs"]
mod ahead;
#[path = "ssh/answers.rs"]
mod answers;
#[path = "ssh/blog.rs"]
mod blog;
#[path = "ssh/broken.rs"]
mod broken;
#[path = "ssh/caller.rs"]
mod caller;
#[path = "ssh/client.rs"]
mod client;
#[path = "ssh/closed.rs"]
mod closed;
#[path = "ssh/device.rs"]
mod device;
#[path = "ssh/domain.rs"]
mod domain;
#[path = "ssh/drafts.rs"]
mod drafts;
#[path = "ssh/ended.rs"]
mod ended;
#[path = "ssh/exported.rs"]
mod exported;
#[path = "ssh/find.rs"]
mod find;
#[path = "ssh/fixes.rs"]
mod fixes;
#[path = "ssh/folder.rs"]
mod folder;
#[path = "ssh/folders.rs"]
mod folders;
#[path = "ssh/full.rs"]
mod full;
#[path = "ssh/github.rs"]
mod github;
#[path = "ssh/given.rs"]
mod given;
#[path = "ssh/hang.rs"]
mod hang;
#[path = "ssh/held.rs"]
mod held;
#[path = "ssh/help.rs"]
mod help;
#[path = "ssh/host.rs"]
mod host;
#[path = "ssh/invites.rs"]
mod invites;
#[path = "ssh/join.rs"]
mod join;
#[path = "ssh/leave.rs"]
mod leave;
#[path = "ssh/lies.rs"]
mod lies;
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
#[path = "ssh/overtaken.rs"]
mod overtaken;
#[path = "ssh/pace.rs"]
mod pace;
#[path = "ssh/pair.rs"]
mod pair;
#[path = "ssh/pasted.rs"]
mod pasted;
#[path = "ssh/photos.rs"]
mod photos;
#[path = "ssh/plain.rs"]
mod plain;
#[path = "ssh/push.rs"]
mod push;
#[path = "ssh/quotes.rs"]
mod quotes;
#[path = "ssh/razed.rs"]
mod razed;
#[path = "ssh/ready.rs"]
mod ready;
#[path = "ssh/removed.rs"]
mod removed;
#[path = "ssh/rest.rs"]
mod rest;
#[path = "ssh/room.rs"]
mod room;
#[path = "ssh/rsync.rs"]
mod rsync;
#[path = "ssh/said.rs"]
mod said;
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
#[path = "ssh/stranger.rs"]
mod stranger;
#[path = "ssh/takeover.rs"]
mod takeover;
#[path = "ssh/told.rs"]
mod told;
#[path = "ssh/tongue.rs"]
mod tongue;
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
#[path = "ssh/words.rs"]
mod words;
#[path = "ssh/wrapped.rs"]
mod wrapped;

use town::Town;

#[test]
fn a_file_from_a_pipe_is_a_page() {
    let town = Town::new();
    let done = town.ssh("wren", &["hi.md"], b"# Hello\n\nFrom a pipe.\n");
    assert_eq!((done.code, done.out.as_str()), (0, ""), "{}", done.err);
    assert!(done.err.starts_with("  hi.md  page  /hi/\n\nhi.md has no date, so it is a page"), "{}", done.err);
    assert!(done.err.contains("makes it a post\n\n1 page\n\n  next\n    lang = \"...\"  in _ink.toml"), "{}", done.err);
    assert!(done.err.contains("\nhttp://wren.localhost/hi/ in "), "{}", done.err);
    let page = town.page("wren", "/hi/");
    assert!(page.contains("From a pipe.") && page.contains("made with <strong>ink<"), "{page}");
    let again = town.ssh("wren", &["/notes/my", "second.md"], b"Two.\n");
    assert!(
        again.err.starts_with("+ notes/my second.md  page  /notes/my-second/\n\n1 new, 1 as before\n"),
        "{}",
        again.err
    );
    let status = town.ssh("wren", &[], b"");
    insta::assert_snapshot!("status", status.out);
    insta::assert_snapshot!("status-empty", Town::new().ssh("wren", &[], b"").out);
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
fn writers_do_not_see_one_another() {
    let town = Town::new();
    town.admit("heron", "heron");
    assert!(town.ssh("wren", &["../heron/hi.md"], b"Mine.\n").ok());
    assert!(town.page("wren", "/heron/hi/").contains("Mine."));
    assert_eq!(town.sftp("heron", "ls\n").out.trim(), "sftp> ls");
}
