//! What a client says of itself before it asks for anything. Some wait for an answer, whether ink goes by it or not.

use std::time::Duration;

use russh::{Channel, ChannelMsg};

use crate::caller::wren;
use crate::town::Town;

/// The answer to what was just asked.
async fn answer(channel: &mut Channel<russh::client::Msg>) -> ChannelMsg {
    tokio::time::timeout(Duration::from_secs(4), channel.wait()).await.expect("it waits for good").unwrap()
}

#[test]
fn whatever_a_client_says_of_itself_is_answered() {
    let town = Town::new();
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut channel = caller.channel_open_session().await.unwrap();
        channel.set_env(true, "NO_COLOR", "1").await.unwrap();
        assert!(matches!(answer(&mut channel).await, ChannelMsg::Success));
        channel.set_env(true, "LANG", "C.UTF-8").await.unwrap();
        assert!(matches!(answer(&mut channel).await, ChannelMsg::Failure));
        channel.request_x11(true, false, "MIT-MAGIC-COOKIE-1", "00", 0).await.unwrap();
        assert!(matches!(answer(&mut channel).await, ChannelMsg::Failure));
        channel.agent_forward(true).await.unwrap();
        assert!(matches!(answer(&mut channel).await, ChannelMsg::Failure));
        channel.exec(true, "ls").await.unwrap();
        assert!(matches!(answer(&mut channel).await, ChannelMsg::Success));
    });
}
