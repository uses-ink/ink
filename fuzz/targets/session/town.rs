//! A server with one writer, `wren`, and one connection of theirs to it.

use std::num::NonZeroU32;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use ink_server::{Account, Door, Keys, Layout, Pace, Ssh, Terms, Writers};
use model::Gate;
use russh::Disconnect;
use russh::client;
use russh::keys::ssh_key::private::Ed25519Keypair;
use russh::keys::{PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use tokio::runtime::{Builder, Runtime};
use tokio::signal::unix::{SignalKind, signal};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use super::press;
use super::within::Within;

pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    let runtime = Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    // As a server does: the fuzzer is not of Rust, and would be ended by a socket that was closed on it.
    runtime.block_on(async { drop(signal(SignalKind::pipe()).unwrap()) });
    runtime
});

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

pub fn key(seed: u8) -> PrivateKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]))
}

fn ssh(within: &Within, idle: Duration) -> Arc<Ssh> {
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
        idle,
        settle: second / 100,
        stop: second / 10,
        quiet: second / 20,
    };
    let terms = Terms { tries: NonZeroU32::MAX, gifts: 2, names: 10, keys: 2, contact: None };
    let door = Arc::new(Door::new(writers, None, terms));
    let gate = Gate::new(&"https://uses.ink".parse().unwrap(), 22);
    let press = press::of(within);
    // Builds that are due are made while one looks, and the visit hears of them.
    RUNTIME.spawn(Arc::clone(&press).wait(std::future::pending()));
    Arc::new(Ssh::new(press, door, Keys::new(layout), gate, pace, key(2)))
}

/// A server that runs, and one connection of `wren` to it.
pub struct Town {
    pub caller: client::Handle<Caller>,
    stop: CancellationToken,
    served: JoinHandle<()>,
}

impl Town {
    /// One whose visits end after this long without a key.
    pub async fn open(within: &Within, idle: Duration) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = listener.local_addr().unwrap();
        let stop = CancellationToken::new();
        let served = tokio::spawn(ssh(within, idle).serve(listener, stop.clone().cancelled_owned()));
        let mut caller = client::connect(Arc::default(), at, Caller).await.unwrap();
        let key = PrivateKeyWithHashAlg::new(Arc::new(key(1)), None);
        assert!(caller.authenticate_publickey("wren", key).await.unwrap().success());
        Self { caller, stop, served }
    }

    pub async fn close(self) {
        let _ = self.caller.disconnect(Disconnect::ByApplication, "", "").await;
        self.stop.cancel();
        self.served.await.unwrap();
    }
}
