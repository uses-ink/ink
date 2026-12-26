mod domain;
mod ends;
mod find;
mod folder;
mod greet;
mod help;
mod history;
mod join;
mod keys;
mod lane;
mod leave;
mod pair;
mod pipe;
mod push;
mod rsync;
mod say;
mod scp;
mod settings;
mod sftp;
mod stats;
mod status;
mod tui;
mod wrapped;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use model::{Handle, Route, Why};
use russh::server::Msg;
use russh::{ChannelReadHalf, ChannelWriteHalf, Error};
use show::{Tone, Words};
use tokio::sync::OwnedSemaphorePermit;
use tokio::task::block_in_place;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::ask::Ask;
use super::denied::Denied;
use super::session::Who;
use super::session::line::Terminal;
use super::{Pace, Ssh};
use crate::door::{Door, Shut};
use crate::keys::Account;
use crate::press::{Desk, Press};
use crate::ssh::ask::Verb;
use crate::took::ms;
use say::{End, Say};

/// One thing asked, and the answer: the reply on stdout, all else on stderr, then how it went as an exit code.
pub struct Talk {
    read: ChannelReadHalf,
    say: Say,
    press: Arc<Press>,
    door: Arc<Door>,
    pace: Pace,
    /// Done once the server stops.
    stop: CancellationToken,
    _seat: OwnedSemaphorePermit,
}

impl Talk {
    /// Said to one who has all the files open that a writer may, over all their sessions.
    const OPEN: &str = "too many of your files are open at once: send or fetch them one after the other";

    /// One on a channel of these ends, shown by this terminal if by any, and in colour or not.
    pub fn new(
        (read, write): (ChannelReadHalf, ChannelWriteHalf<Msg>),
        (terminal, colour): (Option<Terminal>, bool),
        seat: OwnedSemaphorePermit,
        Ssh { press, door, gate, pace, stop, .. }: &Ssh,
    ) -> Self {
        let (gate, idle, paged) = (Arc::clone(gate), pace.idle, AtomicBool::new(false));
        let say = Say { write, terminal, colour, idle, gate, typed: true, paged };
        let (press, door) = (Arc::clone(press), Arc::clone(door));
        Self { read, say, press, door, pace: *pace, stop: stop.clone(), _seat: seat }
    }

    /// Does what is asked and ends the channel.
    pub async fn run(mut self, who: Who, ask: Ask) {
        let start = Instant::now();
        self.say.typed = ask.typed();
        let asked = if let Who::Writer(Account { handle, .. }) = &who {
            Some((handle.clone(), <&'static str>::from(&ask)))
        } else {
            None
        };
        let done = match who {
            Who::Stranger(shown) => self.greet(&shown).await,
            Who::Guest(key, from) => {
                let door = Arc::clone(&self.door);
                match self.join(&door, &key, from).await {
                    Ok((end, None)) => Ok(end),
                    Ok((_, Some(account))) => match block_in_place(|| self.press.sit(&account)) {
                        Ok(desk) => {
                            let end = self.visit(&desk, &account).await;
                            self.press.goodbye(&desk);
                            end
                        }
                        Err(error) => {
                            tracing::error!(handle = %account.handle, error = %Why::of(&error), "a new folder could not be opened");
                            self.say.sorry().await
                        }
                    },
                    Err(error) => Err(error),
                }
            }
            Who::Turned(why) => self.say.no(why).await,
            Who::Late(taken) => self.say.no(Who::late(taken)).await,
            Who::Lost => self.say.sorry().await,
            // The first visit counts all that is in the folder.
            Who::Writer(account) => match block_in_place(|| self.press.sit(&account)) {
                Ok(desk) => {
                    if let Err(why) = block_in_place(|| self.door.seen(&account, self.press.now())) {
                        tracing::warn!(handle = %account.handle, %why, "that a computer was here could not be noted");
                    }
                    let end = self.answer(&desk, &account, ask).await;
                    self.press.goodbye(&desk);
                    end
                }
                Err(error) if matches!(*error, crate::Error::Closed { .. }) => match ask {
                    // Not all of theirs could be deleted the first time.
                    Ask::Leave(Some(who)) if who == account.handle && self.press.leaving(&who) => {
                        self.left(&who, self.press.leave_again(&who).map(|()| true), None).await
                    }
                    _ => self.say.no(&*error).await,
                },
                Err(error) if matches!(*error, crate::Error::Stranger) => self.say.no(Shut::Out).await,
                // Logged where it was found.
                Err(error) if crate::Error::changing(&error) => self.say.no(disk::Error::Changing).await,
                Err(error) => {
                    tracing::error!(handle = %account.handle, error = %Why::of(&error), "a folder could not be opened");
                    self.say.sorry().await
                }
            },
        };
        if let Some((handle, what)) = asked {
            let end = done.as_ref().map_or("gone", Into::into);
            tracing::info!(%handle, what, end, took_ms = ms(start.elapsed()), "answered");
        }
        // An error means that they are gone or read no more. The channel ends all the same, or they would hold it.
        let _ = self.say.end(done.unwrap_or(End::Failed)).await;
    }

    async fn answer(&mut self, desk: &Arc<Desk>, account: &Account, ask: Ask) -> Result<End, Error> {
        match ask {
            Ask::Visit => self.visit(desk, account).await,
            Ask::Status => self.status(desk).await,
            Ask::Stats(numbers) => self.stats(desk, &numbers).await,
            Ask::Help(word) => self.help(word).await,
            Ask::List { place, long } => self.list(desk, &place, long).await,
            Ask::Find(words) => self.search(desk, &words).await,
            Ask::Read(path) => self.read(desk, &path).await,
            Ask::Remove(path) => self.remove(desk, &path).await,
            Ask::Move { from, to, inside } => self.rename(desk, &from, &to, inside).await,
            Ask::Undo(steps) => self.undo(desk, steps).await,
            Ask::History => self.history(desk).await,
            Ask::Invites => self.invites(desk).await,
            Ask::Settings => self.settings(desk).await,
            Ask::Pipe(path) => self.pipe(desk, &path).await,
            Ask::Sftp => self.sftp(desk).await,
            Ask::Scp(target) => self.scp(desk, target).await,
            Ask::Rsync(words) => self.rsync(desk, words).await,
            Ask::Push => self.push(desk).await,
            Ask::Key(wish) => self.key(account, wish).await,
            Ask::Domain(want) => self.domain(desk, account, want).await,
            Ask::Leave(who) => self.leave(desk, account, who).await,
            Ask::No(why) => {
                let end = self.say.no(&why).await?;
                let of_keys = matches!(why, Denied::Key | Denied::Code(_) | Denied::Label(_));
                if of_keys || matches!(why, Denied::Unremoved | Denied::Unnamed) {
                    let keys =
                        self.say.typed(Verb::Keys, &[]).and(Tone::Quiet.say("  your computers, and all you can do"));
                    self.say.note(keys).await?;
                }
                if why == Denied::Domain {
                    let ways = self.say.typed(Verb::Domain, &[]).and(Tone::Quiet.say("  how yours stands"));
                    self.say.note(ways).await?;
                }
                if matches!(why, Denied::Unknown(_) | Denied::Spaced(..) | Denied::Bare(_)) {
                    self.say.note(self.say.typed(Verb::Help, &[]).and(Tone::Quiet.say("  all you can do"))).await?;
                }
                Ok(end)
            }
        }
    }

    /// Where the site of a writer is, as one opens it.
    fn site(&self, handle: &Handle) -> Words {
        match block_in_place(|| self.press.shown(handle)).map(|site| site.at(&Route::home())) {
            Some(site) => Tone::Ink.say(site.to_string()).to(site),
            None => Tone::Ink.say(handle.to_string()),
        }
    }

    /// Says that not all came. They may be there still: only their side of the channel ended, or they stalled.
    async fn cut(&self) -> Result<End, Error> {
        self.say.no("what came last was cut off, so it is not kept").await
    }

    async fn publish(&self, desk: &Arc<Desk>) -> Result<End, Error> {
        self.say.publish(&self.press, desk).await
    }
}
