mod ask;
mod denied;
#[cfg(feature = "fuzz")]
pub mod fuzz;
mod pace;
mod part;
mod scp;
mod session;
mod sftp;
mod stay;
mod talk;
mod typing;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use model::Gate;
use russh::keys::PrivateKey;
use russh::{Disconnect, MethodKind, MethodSet, Preferred, SshId};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::{interval, sleep};
use tokio_util::sync::CancellationToken;
use tracing::Instrument as _;

use crate::crowd::{Crowd, Place, Seat};
use crate::door::Door;
use crate::keys::Keys;
use crate::press::Press;
pub use pace::Pace;

/// What one is told when the server stops while they are on it.
const STOPPING: &str = "ink is stopping for a moment";
/// What a writer is told when one of their connections makes room for somebody else.
const SPARED: &str =
    "all connections are taken and you have most of them, so this one went to somebody else: try again";

use session::{Known, Session, Shown};
use stay::Stay;

/// The ssh server: the only way in. The key someone connects with is their account.
#[derive(Debug)]
pub struct Ssh {
    press: Arc<Press>,
    door: Arc<Door>,
    keys: Keys,
    gate: Arc<Gate>,
    pace: Pace,
    /// Those signing up, who may stay longer than other strangers, and so are fewer.
    guests: Arc<Crowd>,
    config: Arc<russh::server::Config>,
    /// How many connections there were, for the log to tell them apart.
    visits: AtomicU64,
    /// Done once the server stops, for those who would stay otherwise.
    stop: CancellationToken,
}

impl Ssh {
    /// A server that lets in the owners of `keys`, sends others through `door`, publishes through `press`, is
    /// reached at `gate`, and shows itself by `host`.
    #[must_use]
    pub fn new(press: Arc<Press>, door: Arc<Door>, keys: Keys, gate: Gate, pace: Pace, host: PrivateKey) -> Self {
        let mut preferred = Preferred::DEFAULT;
        preferred.key.to_mut().retain(|algorithm| !Shown::forged(algorithm));
        let config = russh::server::Config {
            preferred,
            server_id: SshId::Standard("SSH-2.0-ink".into()),
            methods: MethodSet::from([MethodKind::PublicKey, MethodKind::KeyboardInteractive].as_slice()),
            // The one secret to guess is a writer's one-time word, which the rate by address guards: a wait here would only
            // hold up those with several keys.
            auth_rejection_time: Duration::ZERO,
            max_auth_attempts: pace.keys,
            inactivity_timeout: Some(pace.idle),
            keepalive_interval: Some(pace.idle / 4),
            nodelay: true,
            keys: vec![host],
            ..Default::default()
        };
        let guests = Crowd::new(pace.guests, pace.guests_each, pace.arrivals);
        Self {
            press,
            door,
            keys,
            gate: Arc::new(gate),
            pace,
            guests,
            config: Arc::new(config),
            visits: AtomicU64::new(1),
            stop: CancellationToken::new(),
        }
    }

    /// Takes connections on `listener` until `stop` is done, then waits a little for those there to finish.
    pub async fn serve(self: Arc<Self>, listener: TcpListener, stop: impl Future<Output = ()> + Send) {
        let crowd = Crowd::new(self.pace.connections, self.pace.each, self.pace.arrivals);
        let mut open = JoinSet::new();
        tokio::pin!(stop);
        loop {
            tokio::select! {
                () = &mut stop => break,
                Some(_) = open.join_next() => {}
                accepted = listener.accept() => match accepted {
                    Ok((stream, peer)) => {
                        let from = Place::from(peer.ip());
                        let end = CancellationToken::new();
                        let seat = match crowd.seat(from, end) {
                            Ok(seat) => Arc::new(seat),
                            Err(taken) => {
                                tracing::debug!(peer = %peer.ip(), ?taken, "turned away");
                                continue;
                            }
                        };
                        let ssh = Arc::clone(&self);
                        // On every line about it, however few are logged, and about the builds of what it sent.
                        let id = self.visits.fetch_add(1, Ordering::Relaxed);
                        let visit = tracing::error_span!("visit", id, peer = %peer.ip());
                        let host = async move {
                            if let Err(error) = ssh.host(stream, seat).await {
                                tracing::debug!(%error, "a connection ended badly");
                            }
                        };
                        open.spawn(host.instrument(visit));
                    }
                    Err(error) => {
                        // Out of files, most likely: the next try would fail the same way right now.
                        tracing::error!(%error, "could not take a connection");
                        sleep(Duration::from_millis(100)).await;
                    }
                }
            }
        }
        drop(listener);
        self.stop.cancel();
        // Now, while those who wait for their pictures can be told.
        self.press.halt();
        let _ = tokio::time::timeout(self.pace.stop, async { while open.join_next().await.is_some() {} }).await;
        // What was sent over those cut off now is still built.
        open.shutdown().await;
        self.press.finish(self.pace.stop).await;
    }

    /// One connection, from its first byte to its last, on its seat.
    async fn host(self: Arc<Self>, stream: TcpStream, seat: Arc<Seat>) -> Result<(), russh::Error> {
        let _ = stream.set_nodelay(true);
        let session = Session::new(Arc::clone(&self), Arc::clone(&seat));
        let known = session.known();
        let (mut stay, room) = (Stay::new(Arc::clone(&known), Arc::clone(&seat)), Arc::clone(&session.room));
        let started = russh::server::start_stream(Arc::clone(&self.config), stream, session);
        // It runs here and not on its own, so that it ends with this, whatever it waits for.
        let started = tokio::time::timeout(self.pace.greeting, started);
        let (line, running) = tokio::select! {
            started = started => started.map_err(russh::Error::from)??,
            () = seat.end().cancelled() => return Ok(()),
        };
        tokio::pin!(running);
        let mut rounds = interval(Stay::LOOK.min(self.pace.greeting));
        let parted = self.parted(&room);
        tokio::pin!(parted);
        let mut most = self.pace.greeting;
        let why = loop {
            tokio::select! {
                done = &mut running => return done,
                () = &mut parted => break STOPPING.to_owned(),
                () = seat.end().cancelled() => {
                    tracing::debug!("its seat went to somebody else");
                    // Only a writer is waited for: many others would hold more connections than there are seats.
                    if !matches!(known.get(), Some(Known::Writer(_))) {
                        return Ok(());
                    }
                    most = Stay::LOOK;
                    break SPARED.to_owned();
                }
                _ = rounds.tick() => {}
                () = self.door.removed() => {}
            }
            if let Err(why) = stay.look(&self) {
                break why.to_string();
            }
        };
        let told = async {
            let _ = line.disconnect(Disconnect::ByApplication, why, "en".into()).await;
        };
        let end = async { tokio::join!(told, running).1 };
        tokio::time::timeout(most, end).await.map_err(russh::Error::from)?
    }
}
