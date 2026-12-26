//! Messages on a channel that nothing reads.

use std::time::Duration;

use russh::ChannelMsg;

use crate::caller::{hung_up, wren};
use crate::town::Town;

/// More than russh holds for one channel before it waits for someone to read them.
const UNREAD: usize = 150;

#[test]
fn what_is_sent_before_anything_is_asked_holds_up_nothing() {
    let town = Town::with(|host| host.pace.greeting = Duration::from_millis(700));
    town.runtime.block_on(async {
        let writer = wren(&town).await;
        let mut early = writer.channel_open_session().await.unwrap();
        for _ in 0..UNREAD {
            early.data_bytes(&b"early"[..]).await.unwrap();
        }
        early.exec(true, "").await.unwrap();
        let answered = async { while !matches!(early.wait().await, None | Some(ChannelMsg::Close)) {} };
        tokio::time::timeout(Duration::from_secs(5), answered).await.expect("the server reads no more");
        town.shut_out("wren");
        hung_up(writer).await;
    });
}

#[test]
fn what_nobody_reads_keeps_no_one_connected() {
    let town = Town::with(|host| host.pace.greeting = Duration::from_millis(700));
    town.runtime.block_on(async {
        let writer = wren(&town).await;
        let status = writer.channel_open_session().await.unwrap();
        status.exec(true, "").await.unwrap();
        // The answer has been given, and what still comes on this channel is for no one.
        for _ in 0..UNREAD {
            if status.data_bytes(&b"late"[..]).await.is_err() {
                break;
            }
        }
        town.shut_out("wren");
        hung_up(writer).await;
    });
}
