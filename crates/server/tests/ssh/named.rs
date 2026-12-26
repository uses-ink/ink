//! What ink does by what a client says it is.

use std::borrow::Cow;
use std::sync::Arc;

use russh::client::{Config, Handle, connect};
use russh::{ChannelMsg, SshId};

use crate::caller::{Caller, key};
use crate::town::Town;

/// `wren`, connected with a program that says it is this one.
async fn with(town: &Town, program: &'static str) -> Handle<Caller> {
    let config = Config { client_id: SshId::Standard(Cow::Borrowed(program)), ..Config::default() };
    let mut caller = connect(Arc::new(config), ("127.0.0.1", town.port), Caller).await.unwrap();
    assert!(caller.authenticate_publickey("wren", key("wren")).await.unwrap().success());
    caller
}

/// All that is said on both streams when `sent` is all that comes in after a command.
async fn said(caller: &Handle<Caller>, command: &str, sent: &'static [u8]) -> String {
    let (mut channel, mut said) = (caller.channel_open_session().await.unwrap(), Vec::new());
    channel.exec(true, command).await.unwrap();
    channel.data_bytes(sent).await.unwrap();
    channel.eof().await.unwrap();
    while let Some(message) = channel.wait().await {
        match message {
            ChannelMsg::Data { data: part } | ChannelMsg::ExtendedData { data: part, .. } => {
                said.extend_from_slice(&part);
            }
            ChannelMsg::Close => break,
            _ => {}
        }
    }
    String::from_utf8(said).unwrap()
}

#[test]
fn a_program_that_is_not_ssh_gets_no_colour_with_what_it_sends() {
    let town = Town::new();
    town.runtime.block_on(async {
        for (program, name, colour) in
            [("SSH-2.0-OpenSSH_10.6", "ssh.md", true), ("SSH-2.0-PuTTY_Release_0.85", "putty.md", false)]
        {
            let told = said(&with(&town, program).await, name, b"---\ntitle: a: b\n---\n").await;
            assert!(told.contains(name), "{program}: {told:?}");
            assert_eq!(told.contains('\u{1b}'), colour, "{program}: {told:?}");
        }
    });
}
