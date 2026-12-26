//! What no `ssh` does when asked: hang up in the middle, stay without a word, ask for everything at once.

use std::sync::Arc;
use std::time::Duration;

use russh::client::{self, Handle, KeyboardInteractiveAuthResponse, Msg};
use russh::keys::{PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::{Channel, ChannelMsg, Disconnect};
use russh_sftp::client::SftpSession;

use crate::town::Town;

pub struct Caller;

impl client::Handler for Caller {
    type Error = russh::Error;

    fn check_server_key(
        &mut self,
        _: &PublicKeyOrCertificate,
    ) -> impl Future<Output = Result<bool, russh::Error>> + Send {
        std::future::ready(Ok(true))
    }
}

/// Someone connected who has said nothing yet.
pub async fn call(town: &Town) -> Handle<Caller> {
    client::connect(Arc::default(), ("127.0.0.1", town.port), Caller).await.unwrap()
}

/// The key of `who`, to sign with.
pub fn key(who: &str) -> PrivateKeyWithHashAlg {
    PrivateKeyWithHashAlg::new(Arc::new(Town::key(who)), None)
}

/// `wren`, connected.
pub async fn wren(town: &Town) -> Handle<Caller> {
    writer(town, "wren").await
}

/// A writer, connected.
pub async fn writer(town: &Town, who: &str) -> Handle<Caller> {
    let mut caller = call(town).await;
    assert!(caller.authenticate_publickey(who, key(who)).await.unwrap().success());
    caller
}

pub async fn sftp(caller: &Handle<Caller>) -> Result<Channel<Msg>, russh::Error> {
    let channel = caller.channel_open_session().await?;
    channel.request_subsystem(true, "sftp").await?;
    Ok(channel)
}

/// Fails when the server has not hung up after a few of its rounds.
pub async fn hung_up(caller: Handle<Caller>) {
    // It ends in an error or not; that it ends is what counts.
    let _ = tokio::time::timeout(Duration::from_secs(5), caller).await.expect("the server did not hang up");
}

#[test]
fn a_file_cut_off_halfway_is_not_kept() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut pipe = caller.channel_open_session().await.unwrap();
        pipe.exec(true, "cut.md").await.unwrap();
        assert!(matches!(pipe.wait().await, Some(ChannelMsg::Success)));
        pipe.data_bytes(&b"half a file"[..]).await.unwrap();
        // The server reads one thing after another, so once this is answered it has the half.
        let mut status = caller.channel_open_session().await.unwrap();
        status.exec(true, "").await.unwrap();
        while !matches!(status.wait().await, None | Some(ChannelMsg::Close)) {}
        caller.disconnect(Disconnect::ByApplication, "", "").await.unwrap();
    });
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert_eq!(town.sent("wren"), ["hi.md"]);
    assert!(!town.has("wren", "/cut/"));
}

#[test]
fn an_old_scp_cut_off_halfway_leaves_only_what_was_whole() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut scp = caller.channel_open_session().await.unwrap();
        scp.exec(true, "scp -t /").await.unwrap();
        scp.data_bytes(&b"C0644 5 a.md\nOne.\n\0C0644 9 cut.md\nhalf"[..]).await.unwrap();
        scp.eof().await.unwrap();
        while !matches!(scp.wait().await, None | Some(ChannelMsg::Close)) {}
    });
    assert!(town.page("wren", "/a/").contains("One."));
    assert_eq!(town.sent("wren"), ["a.md"]);
}

#[test]
fn a_push_cut_off_halfway_changes_nothing() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut push = caller.channel_open_session().await.unwrap();
        push.exec(true, "git-receive-pack /").await.unwrap();
        let change = format!("{} {} refs/heads/main\0 report-status", "0".repeat(40), "1".repeat(40));
        let said = format!("{:04x}{change}0000PACK\0\0\0\x02\0\0\0\x09half", change.len() + 4);
        push.data_bytes(said.into_bytes()).await.unwrap();
        push.eof().await.unwrap();
        let mut answer = Vec::new();
        while let Some(message) = push.wait().await {
            match message {
                ChannelMsg::Data { data: said } => answer.extend_from_slice(&said),
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        let answer = String::from_utf8(answer).unwrap();
        assert!(answer.contains("unpack ink could not read what git packed"), "{answer}");
        assert!(answer.contains("ng refs/heads/main"), "{answer}");
    });
    assert_eq!(town.sent("wren"), [""; 0]);
}

#[test]
fn a_client_that_stalls_is_given_up_though_it_still_answers() {
    let town = Town::with(|host| host.pace.idle = Duration::from_millis(400));
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let rsync = ("rsync --server -re. . /", &b"\x1b\0\0\0"[..]);
        for (command, sent) in [
            rsync,
            ("git-receive-pack /", b"0"),
            ("cut.md", b"half"),
            ("scp -t /", b"C0644 5 a.md\nOne.\n\0C0644 9 cut.md\nhalf"),
        ] {
            let mut channel = caller.channel_open_session().await.unwrap();
            channel.exec(true, command).await.unwrap();
            channel.data_bytes(sent).await.unwrap();
            let closed = async { while !matches!(channel.wait().await, None | Some(ChannelMsg::Close)) {} };
            tokio::time::timeout(Duration::from_secs(4), closed).await.expect(command);
        }
        assert!(!caller.is_closed());
    });
    assert!(town.page("wren", "/a/").contains("One."));
    assert_eq!(town.sent("wren"), ["a.md"]);
}

#[test]
fn what_no_scp_says_is_refused_and_reaches_nothing() {
    let town = Town::new();
    for said in
        ["C0644 1 ../x.md\n", "C0644 1 /etc/x\n", "D0755 0 ..\n", "E\n", "hello\n", "C0644 99999999999999 x.md\n"]
    {
        let done = town.ssh("wren", &["scp -r -t /"], said.as_bytes());
        assert_eq!(done.code, 1, "{said:?}: {} {}", done.out, done.err);
    }
    assert_eq!(town.sent("wren"), [""; 0]);
}

#[test]
fn a_stranger_is_hung_up_on_and_so_is_a_key_taken_off() {
    let town = Town::with(|host| host.pace.greeting = Duration::from_millis(700));
    town.runtime.block_on(async {
        let mut stranger = call(&town).await;
        let answer = stranger.authenticate_keyboard_interactive_start("robin", None).await.unwrap();
        assert!(matches!(answer, KeyboardInteractiveAuthResponse::Success));
        let writer = wren(&town).await;
        town.shut_out("wren");
        tokio::join!(hung_up(stranger), hung_up(writer));
    });
}

#[test]
fn a_connection_has_only_so_many_channels() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut open = Vec::new();
        for _ in 0..8 {
            open.push(sftp(&caller).await.unwrap());
        }
        assert!(sftp(&caller).await.is_err());
    });
}

#[test]
fn a_file_left_open_holds_up_nothing_and_is_not_kept() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let session = SftpSession::new(sftp(&caller).await.unwrap().into_stream()).await.unwrap();
        let _left = session.create("open.md").await.unwrap();
        session.write("a.md", b"One.\n").await.unwrap_or_else(|error| panic!("{error}"));
        let live = async {
            while !town.has("wren", "/a/") {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(8), live).await.expect("the site was not built");
        // While it is still open: to drop it is to close it, and then it is kept.
        assert_eq!(town.sent("wren"), ["a.md"]);
    });
}
