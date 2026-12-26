//! A writer whose connection dropped, who sends the same again before the server has given the first one up.

use std::time::Duration;

use russh::Channel;
use russh::ChannelMsg;
use russh::client::Msg;
use tokio::time::{Instant, timeout};

use crate::blog::{push, taken, within};
use crate::caller::{Caller, wren};
use crate::rsync::fine;
use crate::town::Town;

fn hasty() -> Town {
    Town::with(|host| host.share.silence = Duration::from_millis(500))
}

/// Says this much on a channel for `command`, and then nothing more.
async fn frozen(town: &Town, command: &str, sent: &[u8]) -> (russh::client::Handle<Caller>, Channel<Msg>) {
    let caller = wren(town).await;
    let mut channel = caller.channel_open_session().await.unwrap();
    channel.exec(true, command).await.unwrap();
    while !matches!(channel.wait().await, Some(ChannelMsg::Success)) {}
    channel.data_bytes(sent.to_vec()).await.unwrap();
    (caller, channel)
}

/// All that is said to a client beside the files, until its channel is closed.
async fn heard(channel: &mut Channel<Msg>) -> String {
    let mut said = Vec::new();
    while let Some(message) = channel.wait().await {
        match message {
            ChannelMsg::ExtendedData { data: bytes, .. } => said.extend_from_slice(&bytes),
            ChannelMsg::Close => break,
            _ => {}
        }
    }
    String::from_utf8(said).unwrap()
}

/// Waits until the first of two files is in the folder.
async fn kept(town: &Town, name: &str) {
    let came = async {
        while !town.holds("wren", name) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    timeout(Duration::from_secs(4), came).await.expect("the first file never came");
}

#[test]
fn a_newer_upload_takes_over_from_a_frozen_one_and_keeps_what_was_whole() {
    let town = hasty();
    town.runtime.block_on(async {
        let (_caller, mut old) = frozen(&town, "scp -t /", b"C0644 5 a.md\nOne.\n\0C0644 9 cut.md\nhalf").await;
        kept(&town, "a.md").await;
        town.write("b.md", "Two.\n");
        let start = Instant::now();
        tokio::task::block_in_place(|| fine(&town.rsync("wren", &["b.md"], "/")));
        assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
        let said = heard(&mut old).await;
        assert!(said.contains("a newer one took over: files that came whole are kept"), "{said}");
    });
    assert_eq!(town.folder("wren").keys().collect::<Vec<_>>(), ["a.md", "b.md"]);
    assert!(town.has("wren", "/a/") && town.has("wren", "/b/"));
}

#[test]
fn an_rsync_that_is_taken_over_says_what_is_kept_unless_it_was_a_dry_run() {
    let town = hasty();
    town.write("a.md", "One.\n");
    town.runtime.block_on(async {
        let sent = [("-re.", "files that came whole are kept"), ("-nre.", "a dry run changes nothing")];
        for (flags, kept) in sent {
            let (_caller, mut old) = frozen(&town, &format!("rsync --server {flags} . /"), b"\x1b\0\0\0").await;
            tokio::task::block_in_place(|| fine(&town.rsync("wren", &["a.md"], "/")));
            let said = heard(&mut old).await;
            assert!(said.contains(&format!("a newer one took over: {kept}")), "{said}");
        }
    });
}

#[test]
fn a_push_takes_over_from_a_frozen_one() {
    let town = within(hasty(), &[]);
    town.runtime.block_on(async {
        let change = format!("{} {} refs/heads/main\0 report-status", "0".repeat(40), "1".repeat(40));
        let said = format!("{:04x}{change}0000PACK\0\0\0\x02\0\0\0\x09", change.len() + 4);
        let (_caller, mut old) = frozen(&town, "git-receive-pack /", said.as_bytes()).await;
        let start = Instant::now();
        let done = tokio::task::block_in_place(|| push(&town, &["main"]));
        taken(&done);
        assert!(done.err.contains("waiting for your earlier upload"), "{}", done.err);
        assert!(start.elapsed() < Duration::from_secs(4), "{:?}", start.elapsed());
        let said = heard(&mut old).await;
        assert!(said.contains("a newer one took over: nothing of this push is live"), "{said}");
    });
    assert!(town.has("wren", "/hi/"));
}

#[test]
fn one_who_waits_is_told_at_once() {
    let town = Town::new();
    town.runtime.block_on(async {
        let (caller, _old) = frozen(&town, "scp -t /", b"C0644 5 a.md\nOne.\n\0").await;
        kept(&town, "a.md").await;
        let mut new = caller.channel_open_session().await.unwrap();
        new.exec(true, "scp -t /").await.unwrap();
        let told = async {
            loop {
                if let Some(ChannelMsg::ExtendedData { data: bytes, .. }) = new.wait().await {
                    return String::from_utf8(bytes.to_vec()).unwrap();
                }
            }
        };
        let said = timeout(Duration::from_secs(3), told).await.expect("it waits without a word");
        assert!(said.contains("waiting for your earlier upload"), "{said}");
    });
}
