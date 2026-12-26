//! An old scp that says nothing after the last byte of a file: whether it was through goes by how the channel ends.

use russh::{ChannelMsg, Disconnect};

use crate::caller::wren;
use crate::town::Town;

/// How a client leaves.
#[derive(Debug, Clone, Copy)]
enum End {
    /// It says that it sends no more.
    Eof,
    /// It closes the channel, and says no more than that.
    Close,
    /// The connection is gone.
    Lost,
}

/// What `a.md` holds after a client sent this and left so, where there was one before.
fn left(town: &Town, sent: &'static [u8], end: End) -> Vec<u8> {
    assert!(town.ssh("wren", &["a.md"], b"Old.").ok());
    // Held until the end: to drop it is to hang up.
    let _held = town.runtime.block_on(async {
        let caller = wren(town).await;
        let scp = caller.channel_open_session().await.unwrap();
        scp.exec(true, "scp -t a.md").await.unwrap();
        scp.data_bytes(sent).await.unwrap();
        // The server reads one thing after another, so once this is answered it has all of that.
        let mut other = caller.channel_open_session().await.unwrap();
        other.exec(true, "ls").await.unwrap();
        while !matches!(other.wait().await, None | Some(ChannelMsg::Close)) {}
        match end {
            End::Eof => scp.eof().await.unwrap(),
            End::Close => scp.close().await.unwrap(),
            End::Lost => caller.disconnect(Disconnect::ByApplication, "", "").await.unwrap(),
        }
        (caller, scp)
    });
    // One old scp of a writer after the other: once this is taken, that one is through.
    town.write("next.md", "Next.\n");
    assert_eq!(town.scp("wren", &["-O", "next.md"], "/").code, 0);
    town.folder("wren")["a.md"].clone().unwrap()
}

#[test]
fn a_file_that_is_all_here_is_kept_when_the_client_ends_and_not_when_the_connection_does() {
    let town = Town::new();
    for (end, kept) in [(End::Eof, "New."), (End::Close, "New."), (End::Lost, "Old.")] {
        assert_eq!(left(&town, b"C0644 4 a.md\nNew.", end), kept.as_bytes(), "{end:?}");
    }
}

#[test]
fn a_file_scp_could_not_read_to_its_end_is_told_by_what_it_says_after_it() {
    let town = Town::new();
    // OpenSSH fills it with zeros, and says what was wrong before it ends.
    let filled = b"C0644 6 a.md\nNew\0\0\0\x01a.md: Input/output error\n";
    assert_eq!(left(&town, filled, End::Eof), b"Old.");
}
