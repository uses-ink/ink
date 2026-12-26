//! Commands asked one after another on one connection.

use std::time::Duration;

use russh::client::Msg;
use russh::{Channel, ChannelMsg};

use super::town::{RUNTIME, Town};
use super::within::Within;

/// All one channel says, on both of its streams.
async fn heard(mut channel: Channel<Msg>, command: &[u8], sent: &[u8], terminal: bool) -> Vec<u8> {
    let mut said = Vec::new();
    if terminal {
        channel.request_pty(true, "xterm", 80, 24, 0, 0, &[]).await.unwrap();
    }
    // So that whatever steers a terminal is what was sent, not the colour of ink.
    channel.set_env(true, "NO_COLOR", "1").await.unwrap();
    channel.exec(true, command).await.unwrap();
    // It may be done before it was sent all there is.
    let _ = channel.data_bytes(sent.to_vec()).await;
    let _ = channel.eof().await;
    while let Some(message) = channel.wait().await {
        match message {
            ChannelMsg::Data { data: bytes } | ChannelMsg::ExtendedData { data: bytes, .. } => {
                said.extend_from_slice(&bytes);
            }
            ChannelMsg::Close => break,
            _ => {}
        }
    }
    // What a terminal is sent steers it, as it should.
    if terminal { Vec::new() } else { said }
}

/// Asks each in turn on one connection, and says what each was told.
pub fn visit(within: &Within, asks: &[(Vec<u8>, &[u8], bool)]) -> Vec<Vec<u8>> {
    RUNTIME.block_on(async {
        let town = Town::open(within, Duration::from_secs(4)).await;
        let mut all = Vec::new();
        for (command, sent, terminal) in asks {
            // An account that was left, or a key that was removed, is hung up on.
            let Ok(channel) = town.caller.channel_open_session().await else { break };
            let said = tokio::time::timeout(Duration::from_secs(8), heard(channel, command, sent, *terminal));
            let said = said.await;
            assert!(said.is_ok(), "{} did not end", command.escape_ascii());
            all.extend(said);
        }
        town.close().await;
        all
    })
}
