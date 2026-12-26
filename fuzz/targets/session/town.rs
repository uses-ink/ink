//! A server with one writer, `wren`, and one connection of theirs to it.

use std::num::NonZeroU32;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use ink_server::{Account, Door, Keys, Layout, Pace, Ssh, Terms, Writers};
use model::Gate;
use russh::client::{self, Msg};
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::keys::{PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh::{Channel, ChannelMsg, Disconnect};
use tokio::runtime::{Builder, Runtime};
use tokio::signal::unix::{SignalKind, signal};
use tokio_util::sync::CancellationToken;

use super::press;
use super::within::Within;

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    let runtime = Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    // As a server does: the fuzzer is not of Rust, and would be ended by a socket that was closed on it.
    runtime.block_on(async { drop(signal(SignalKind::pipe()).unwrap()) });
    runtime
});

struct Caller;

impl client::Handler for Caller {
    type Error = russh::Error;

    fn check_server_key(
        &mut self,
        _: &PublicKeyOrCertificate,
    ) -> impl Future<Output = Result<bool, russh::Error>> + Send {
        std::future::ready(Ok(true))
    }
}

fn key(seed: u8) -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
}

fn ssh(within: &Within) -> Arc<Ssh> {
    let layout = Layout::new(within.path("ink"));
    let writers = Writers::new(layout.clone());
    writers.admit(&Account { handle: "wren".parse().unwrap(), key: key(1).public_key().clone() }).unwrap();
    let second = Duration::from_secs(1);
    let pace = Pace {
        connections: 9,
        each: 9,
        arrivals: NonZeroU32::MAX,
        guests: 9,
        guests_each: 9,
        channels: 8,
        keys: 6,
        greeting: second * 4,
        joining: second * 2,
        idle: second * 4,
        settle: second / 100,
        stop: second / 10,
        quiet: second / 20,
    };
    let terms = Terms { tries: NonZeroU32::MAX, gifts: 2, keys: 2, contact: None };
    let door = Arc::new(Door::new(writers, None, terms));
    let gate = Gate::new(&"https://uses.ink".parse().unwrap(), 22);
    Arc::new(Ssh::new(press::of(within), door, Keys::new(layout), gate, pace, key(2)))
}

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
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = listener.local_addr().unwrap();
        let stop = CancellationToken::new();
        let served = tokio::spawn(ssh(within).serve(listener, stop.clone().cancelled_owned()));
        let mut caller = client::connect(Arc::default(), at, Caller).await.unwrap();
        let key = PrivateKeyWithHashAlg::new(Arc::new(key(1)), None);
        assert!(caller.authenticate_publickey("wren", key).await.unwrap().success());
        let mut all = Vec::new();
        for (command, sent, terminal) in asks {
            // An account that was left, or a key that was removed, is hung up on.
            let Ok(channel) = caller.channel_open_session().await else { break };
            let said = tokio::time::timeout(Duration::from_secs(8), heard(channel, command, sent, *terminal));
            let said = said.await;
            assert!(said.is_ok(), "{} did not end", command.escape_ascii());
            all.extend(said);
        }
        let _ = caller.disconnect(Disconnect::ByApplication, "", "").await;
        stop.cancel();
        served.await.unwrap();
        all
    })
}
