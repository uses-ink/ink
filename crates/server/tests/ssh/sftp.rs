//! A file that is deleted, renamed or read while it is open for writing, as a program over `sshfs` may, and what clients
//! other than `sftp` go by.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::Stdio;

use russh::client::Msg;
use russh::{Channel, ChannelMsg};
use russh_sftp::client::SftpSession;
use russh_sftp::client::fs::File;
use russh_sftp::protocol::{FileAttributes, OpenFlags};
use tokio::io::AsyncWriteExt as _;

use crate::caller::{sftp, wren};
use crate::town::Town;

/// Has a session do something, and gives what is in the folder after it.
fn after<F: Future<Output = ()>>(act: impl FnOnce(SftpSession) -> F) -> Vec<(String, String)> {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let session = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        session.create("old.md").await.unwrap().shutdown().await.unwrap();
        session.write("old.md", b"Old.\n").await.unwrap();
        act(session).await;
    });
    let folder = town.folder("wren").into_iter();
    folder.map(|(name, bytes)| (name, String::from_utf8(bytes.unwrap_or_default()).unwrap())).collect()
}

async fn open(session: &SftpSession, name: &str) -> File {
    let flags = OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE;
    let mut file = session.open_with_flags(name, flags).await.unwrap();
    file.write_all(b"New.\n").await.unwrap();
    file
}

fn files(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter().map(|&(name, text)| (name.to_owned(), text.to_owned())).collect()
}

#[test]
fn one_deleted_while_open_stays_deleted() {
    for name in ["old.md", "new.md"] {
        let left = after(|session| async move {
            let mut file = open(&session, name).await;
            session.remove_file(name).await.unwrap();
            assert!(session.metadata(name).await.is_err());
            file.write_all(b"More.\n").await.unwrap();
            file.shutdown().await.unwrap();
        });
        let kept = if name == "old.md" { files(&[]) } else { files(&[("old.md", "Old.\n")]) };
        assert_eq!(left, kept, "{name}");
    }
}

#[test]
fn a_folder_with_a_file_on_its_way_there_is_not_empty() {
    let left = after(|session| async move {
        session.create_dir("in").await.unwrap();
        let mut file = open(&session, "in/a.md").await;
        assert!(session.remove_dir("in").await.is_err());
        file.shutdown().await.unwrap();
    });
    assert!(left.contains(&("in/a.md".to_owned(), "New.\n".to_owned())), "{left:?}");
}

#[test]
fn one_renamed_while_open_is_kept_under_its_new_name_alone() {
    for name in ["old.md", "new.md"] {
        let left = after(|session| async move {
            let mut file = open(&session, name).await;
            session.rename(name, "then.md").await.unwrap();
            assert!(session.metadata(name).await.is_err());
            assert_eq!(session.metadata("then.md").await.unwrap().size, Some(5));
            file.shutdown().await.unwrap();
        });
        let mut kept = files(&[("then.md", "New.\n")]);
        if name == "new.md" {
            kept.insert(0, ("old.md".to_owned(), "Old.\n".to_owned()));
        }
        assert_eq!(left, kept, "{name}");
    }
}

#[test]
fn a_folder_renamed_takes_what_is_open_in_it_along() {
    let left = after(|session| async move {
        session.create_dir("in").await.unwrap();
        let mut file = open(&session, "in/a.md").await;
        session.rename("in", "out").await.unwrap();
        file.shutdown().await.unwrap();
    });
    assert_eq!(left, files(&[("old.md", "Old.\n"), ("out", ""), ("out/a.md", "New.\n")]));
}

#[test]
fn a_new_file_is_read_while_it_is_written() {
    after(|session| async move {
        let file = open(&session, "new.md").await;
        assert_eq!(session.read("new.md").await.unwrap(), b"New.\n");
        drop(file);
    });
}

/// `asyncssh` and others send all of a file at once, and show whichever answer they read last.
#[test]
fn every_answer_about_a_file_not_taken_says_why() {
    after(|session| async move {
        let mut file = open(&session, "big.md").await;
        for _ in 0..2 {
            let why = file.set_metadata(FileAttributes { size: Some(1 << 30), ..FileAttributes::empty() }).await;
            assert!(why.unwrap_err().to_string().contains("big.md is larger than"));
        }
        assert!(file.shutdown().await.unwrap_err().to_string().contains("big.md is larger than"));
    });
}

/// `rclone sync`, `lftp mirror` and `rsync -a` onto an `sshfs` send again what has another time than theirs.
#[test]
fn when_a_file_last_changed_is_kept_as_it_was_said() {
    const THEN: u32 = 1_000_000_000;
    let then = || FileAttributes { mtime: Some(THEN), atime: Some(THEN), ..FileAttributes::empty() };
    after(|session| async move {
        session.set_metadata("old.md", then()).await.unwrap();
        assert_eq!(session.metadata("old.md").await.unwrap().mtime, Some(THEN));
        for by_name in [true, false] {
            let mut file = open(&session, "new.md").await;
            if by_name {
                session.set_metadata("new.md", then()).await.unwrap();
            } else {
                file.set_metadata(then()).await.unwrap();
            }
            assert_eq!(session.metadata("new.md").await.unwrap().mtime, Some(THEN));
            file.shutdown().await.unwrap();
            let kept = session.metadata("new.md").await.unwrap();
            assert_eq!((kept.mtime, kept.size), (Some(THEN), Some(5)));
        }
        session.create_dir("in").await.unwrap();
        session.set_metadata("in", then()).await.unwrap();
        session.set_metadata("/", then()).await.unwrap();
        assert!(session.set_metadata("gone.md", then()).await.is_err());
    });
}

/// The `pscp` of `PuTTY` leaves at the first thing refused, and shows only what it was told until then.
#[test]
fn why_something_is_refused_is_said_before_that_it_is() {
    /// The next thing said, and whether it is an answer of sftp.
    async fn said(channel: &mut Channel<Msg>) -> (bool, Vec<u8>) {
        loop {
            match channel.wait().await.unwrap() {
                ChannelMsg::Data { data: bytes } => return (true, bytes.to_vec()),
                ChannelMsg::ExtendedData { data: bytes, .. } => return (false, bytes.to_vec()),
                _ => {}
            }
        }
    }
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut channel = sftp(&caller).await.unwrap();
        // The version it speaks.
        channel.data_bytes(&b"\0\0\0\x05\x01\0\0\0\x03"[..]).await.unwrap();
        assert!(said(&mut channel).await.0);
        // `rmdir off`, which is not there.
        channel.data_bytes(&b"\0\0\0\x0c\x0f\0\0\0\x07\0\0\0\x03off"[..]).await.unwrap();
        assert_eq!(said(&mut channel).await, (false, b"off is not there\n".to_vec()));
        assert!(said(&mut channel).await.0);
    });
}

#[test]
fn a_session_left_open_is_built_once_it_is_quiet() {
    let town = Town::new();
    town.write("a.md", "One.\n");
    let mut client = town.client("sftp", "wren");
    let mut child = client
        .args(["-b", "-", "127.0.0.1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(b"put a.md\n").unwrap();
    let mut said = BufReader::new(child.stderr.take().unwrap()).lines().map(Result::unwrap);
    assert!(said.any(|line| line.starts_with("http://wren.localhost/a/ in ")));
    assert!(town.page("wren", "/a/").contains("One."));
    input.write_all(b"rm a.md\n").unwrap();
    drop(input);
    assert!(said.any(|line| line.contains("a.md  removed")));
    assert!(child.wait().unwrap().success());
}
