//! A server that is told to stop while writers are connected.

use std::time::Duration;

use russh::client::Handle;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::OpenFlags;
use tokio::io::AsyncWriteExt as _;
use tokio::time::timeout;

use crate::caller::{Caller, hung_up, sftp, wren};
use crate::town::Town;

/// One that waits long for those who are connected, so that a test tells who it did not wait for, and not long to see that
/// one asks for nothing more.
fn patient() -> Town {
    Town::with(|host| (host.pace.stop, host.pace.quiet) = (Duration::from_secs(30), Duration::from_millis(50)))
}

async fn session(caller: &Handle<Caller>) -> SftpSession {
    SftpSession::new(sftp(caller).await.unwrap().into_stream()).await.unwrap()
}

#[test]
fn an_sftp_session_with_nothing_under_way_ends_when_the_server_stops() {
    let mut town = patient();
    let served = town.served.take().unwrap();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let session = session(&caller).await;
        let mut file = session.create("a.md").await.unwrap();
        file.write_all(b"One.\n").await.unwrap();
        file.shutdown().await.unwrap();
        town.stop.cancel();
        timeout(Duration::from_secs(3), served).await.expect("it waits for an idle session").unwrap();
    });
}

#[test]
fn a_file_open_for_writing_is_waited_for_when_the_server_stops() {
    let mut town = patient();
    let mut served = town.served.take().unwrap();
    town.runtime.block_on(async {
        let (caller, idle) = (wren(&town).await, wren(&town).await);
        let (session, nothing) = (session(&caller).await, self::session(&idle).await);
        let flags = OpenFlags::CREATE | OpenFlags::WRITE;
        let mut file = session.open_with_flags("a.md", flags).await.unwrap();
        town.stop.cancel();
        // The other one, with nothing under way, is sent home: the server has looked at who is at work by then.
        hung_up(idle).await;
        assert!(!served.is_finished());
        file.write_all(b"One.\n").await.unwrap();
        file.shutdown().await.unwrap();
        timeout(Duration::from_secs(3), &mut served).await.expect("it waits still").unwrap();
        drop(nothing);
    });
    assert!(town.page("wren", "/a/").contains("One."));
}
