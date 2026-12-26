//! The room of a folder, however it is come at.

use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use tokio::io::AsyncWriteExt as _;

use crate::blog::{commit, push, within};
use crate::caller::{sftp, wren};
use crate::town::Town;

#[test]
fn more_room_is_there_for_the_builder_that_is_ready_too() {
    let town = Town::with(|host| host.room.total_bytes = 10);
    let first = town.ssh("wren", &["a.md"], b"Hi.\n");
    assert_eq!(first.code, 0, "{}", first.err);
    town.writers.allow(&"wren".parse().unwrap(), Some(model::Size(1000))).unwrap();
    let sent = town.ssh("wren", &["b.md"], b"A post longer than ten bytes.\n");
    assert!(sent.code == 0 && town.has("wren", "/b/"), "{}", sent.err);
}

fn long() -> String {
    "A line of a long post.\n".repeat(100)
}

fn smaller() -> Town {
    let town = Town::with(|host| host.room.file_bytes = 1000);
    town.put("wren", "long.md", &long());
    town
}

#[test]
fn a_push_goes_on_past_a_file_from_before_the_limit_was_smaller() {
    let town = within(smaller(), &[("long.md", &long())]);
    let done = push(&town, &["main"]);
    assert!(done.ok() && town.holds("wren", "hi.md"), "{}", done.err);
}

#[test]
fn a_push_with_a_file_too_big_and_none_from_before_is_taken() {
    let town = within(Town::with(|host| host.room.file_bytes = 1000), &[("long.md", &long())]);
    let done = push(&town, &["main"]);
    assert!(done.ok() && town.holds("wren", "hi.md"), "{}", done.err);
}

#[test]
fn what_is_there_already_is_not_refused_for_its_size() {
    let town = smaller();
    town.write("blog/long.md", &long());
    let same = town.rsync("wren", &["-rc", "blog/"], "/");
    let shorter = "A line of a long post.\n".repeat(90);
    let edit = town.ssh("wren", &["long.md"], shorter.as_bytes());
    assert_eq!((same.code, edit.code), (0, 0));
}

/// Files that are kept a few at a time must not be counted twice meanwhile, the old and the new.
#[test]
fn a_nearly_full_folder_takes_all_its_files_anew_and_longer() {
    let names: Vec<_> = (0..20).map(|at| format!("{at}.md")).collect();
    let text = |length| "x".repeat(length);
    let first = text(90);
    let files: Vec<_> = names.iter().map(|name| (name.as_str(), first.as_str())).collect();
    let town = within(Town::with(|host| host.room.total_bytes = 2000), &files);
    let pushed = push(&town, &["main"]);
    assert!(pushed.ok(), "{}", pushed.err);
    let longer = text(91);
    let files: Vec<_> = names.iter().map(|name| (name.as_str(), longer.as_str())).collect();
    commit(&town, &files);
    let pushed = push(&town, &["main"]);
    assert!(pushed.ok(), "{}", pushed.err);
    for name in &names {
        town.write(&format!("blog/{name}"), &text(92));
    }
    let sent = town.rsync("wren", &["-rc", "--exclude=.git", "blog/"], "/");
    assert_eq!(sent.code, 0, "{}", sent.err);
}

#[test]
fn two_sessions_do_not_bring_a_folder_past_its_room() {
    let town = Town::with(|host| (host.room.total_bytes, host.room.files) = (100, 4));
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let one = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        let two = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        let flags = OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE;
        let text = [b'x'; 60];
        let mut first = one.open_with_flags("_a.txt", flags).await.unwrap();
        first.write_all(&text).await.unwrap();
        first.shutdown().await.unwrap();
        for at in 0..20 {
            // Refused once there is no room left, at one step or another.
            if let Ok(mut file) = one.open_with_flags("_a.txt", flags).await {
                drop(file.write_all(&text).await);
                drop(two.rename("_a.txt", format!("_{at}.txt")).await);
                drop(file.shutdown().await);
            }
        }
    });
    let folder = town.folder("wren");
    let bytes: usize = folder.values().flatten().map(Vec::len).sum();
    assert!(
        bytes <= 100 && folder.len() <= 4,
        "room 4 files, 100 bytes; it holds {} files, {bytes} bytes",
        folder.len()
    );
}
