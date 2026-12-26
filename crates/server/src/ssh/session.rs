mod idle;
pub mod line;
mod start;
mod who;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use model::{Gate, Handle, Why};
use russh::keys::PublicKey;
use russh::server::{Auth, ChannelOpenHandle, Handler, Msg, PublicKeyOffer, Response, VerifiedPublicKey};
use russh::{Channel, ChannelId, ChannelOpenFailure, Error, Pty};
use tokio::sync::Semaphore;

use super::Ssh;
use super::ask::Ask;
use crate::crowd::Place;
use crate::keys::{Account, Keys};
use line::Line;
pub use who::{Known, Shown, Who};

/// One connection: who it is, and the channels it has not yet said what for.
pub struct Session {
    ssh: Arc<Ssh>,
    from: Place,
    who: Who,
    /// How many keys they showed. russh counts only those refused.
    offers: usize,
    known: Arc<OnceLock<Known>>,
    pub(super) room: Arc<Semaphore>,
    /// The channels with nothing running on them.
    waiting: BTreeMap<ChannelId, Line>,
}

impl Session {
    pub fn new(ssh: Arc<Ssh>, from: Place) -> Self {
        let room = Arc::new(Semaphore::new(ssh.pace.channels));
        Self {
            ssh,
            from,
            who: Who::Stranger(Shown::default()),
            offers: 0,
            known: Arc::default(),
            room,
            waiting: BTreeMap::new(),
        }
    }

    /// The account they came in with, once they have.
    pub fn known(&self) -> Arc<OnceLock<Known>> {
        Arc::clone(&self.known)
    }

    /// Whose key it is.
    fn whose(&mut self, key: &PublicKey) -> Option<Handle> {
        tokio::task::block_in_place(|| self.ssh.keys.find(key)).unwrap_or_else(|error| {
            tracing::error!(error = %Why::of(&error), "a key could not be looked up");
            self.who = Who::Lost;
            None
        })
    }
}

#[expect(clippy::unused_async_trait_impl, reason = "the trait asks for futures, and `async fn` is how one is written")]
impl Handler for Session {
    type Error = Error;

    /// A key no one has is refused, so that a client with several goes on to the next, unless they came to sign up.
    /// One who signs without having asked comes by here too.
    async fn auth_publickey_offered(&mut self, user: &str, offer: PublicKeyOffer<'_>) -> Result<Auth, Error> {
        // They go on, to be told what to do, but no more is looked up for them.
        if self.offers >= self.ssh.pace.keys {
            return Ok(Auth::reject());
        }
        self.offers += 1;
        if Shown::forged(offer.algorithm) {
            if let Who::Stranger(shown) = &mut self.who {
                shown.old = true;
            }
            return Ok(Auth::reject());
        }
        if self.whose(offer.public_key).is_some() {
            return Ok(Auth::Accept);
        }
        // The first will do, and is theirs once they have signed with it.
        if user == Gate::JOIN {
            return Ok(Auth::Accept);
        }
        if let Who::Stranger(shown) = &mut self.who {
            shown.keys.push(Keys::print(offer.public_key));
        }
        Ok(Auth::reject())
    }

    async fn auth_publickey(&mut self, user: &str, key: VerifiedPublicKey<'_>) -> Result<Auth, Error> {
        let Some(handle) = self.whose(key.public_key) else {
            if user != Gate::JOIN || self.who == Who::Lost {
                return Ok(Auth::reject());
            }
            // Told so once inside, and gone after the greeting as any stranger.
            self.who = match self.ssh.guests.seat(self.from) {
                Some(seat) => {
                    self.known.get_or_init(|| Known::Guest(key.public_key.clone(), seat));
                    Who::Guest(key.public_key.clone(), self.from)
                }
                None => Who::Late,
            };
            return Ok(Auth::Accept);
        };
        let account = Account { handle, key: key.public_key.clone() };
        self.who = Who::signed(&account);
        self.known.get_or_init(|| Known::Writer(account));
        Ok(Auth::Accept)
    }

    /// Clients try this once their keys are used up. It lets a stranger in only to be told so: a refusal here
    /// would show as `Permission denied`, which says nothing of what to do.
    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        _: &str,
        _: &str,
        _: Option<Response<'a>>,
    ) -> Result<Auth, Error> {
        Ok(Auth::Accept)
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: ChannelOpenHandle,
        _: &mut russh::server::Session,
    ) -> Result<(), Error> {
        if let Ok(place) = Arc::clone(&self.room).try_acquire_owned() {
            self.waiting.insert(channel.id(), Line::new(channel, place));
            reply.accept().await;
        } else {
            reply.reject(ChannelOpenFailure::ResourceShortage).await;
        }
        Ok(())
    }

    async fn channel_close(&mut self, id: ChannelId, _: &mut russh::server::Session) -> Result<(), Error> {
        self.waiting.remove(&id);
        Ok(())
    }

    async fn pty_request(
        &mut self,
        id: ChannelId,
        kind: &str,
        columns: u32,
        rows: u32,
        _: u32,
        _: u32,
        _: &[(Pty, u32)],
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        if let Some(line) = self.waiting.get_mut(&id) {
            line.show(kind, (columns, rows));
        }
        session.channel_success(id)
    }

    async fn env_request(
        &mut self,
        id: ChannelId,
        name: &str,
        value: &str,
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        // Some clients wait for an answer before they ask for anything.
        let taken = self.waiting.get_mut(&id).is_some_and(|line| line.set(name, value));
        if taken { session.channel_success(id) } else { session.channel_failure(id) }
    }

    async fn x11_request(
        &mut self,
        id: ChannelId,
        _: bool,
        _: &str,
        _: &str,
        _: u32,
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        session.channel_failure(id)
    }

    async fn shell_request(&mut self, id: ChannelId, session: &mut russh::server::Session) -> Result<(), Error> {
        self.start(id, Ask::Visit, session).await
    }

    async fn exec_request(
        &mut self,
        id: ChannelId,
        command: &[u8],
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        self.start(id, Ask::read(command), session).await
    }

    async fn subsystem_request(
        &mut self,
        id: ChannelId,
        name: &str,
        session: &mut russh::server::Session,
    ) -> Result<(), Error> {
        if name == "sftp" { self.start(id, Ask::Sftp, session).await } else { session.channel_failure(id) }
    }
}
