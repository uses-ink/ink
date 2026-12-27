use std::sync::Arc;

use disk::{Boot, Sight};
use exn::OptionExt;
use model::{Order, Tells, Why};
use tokio::time::Instant;

use super::bench::{Given, Rank, Seat};
use super::told::Teller;
use super::worker::Job;
use super::{Desk, Press, Tell};
use crate::error::Error;

/// What came of a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Came {
    /// The site is the folder as sent.
    Live,
    /// There was no room for it, or to make it safe.
    Short,
    /// The site is as it was, for another reason.
    Not,
}

impl Press {
    /// Builds what a writer has at their desk, once it is their turn.
    pub(super) async fn first(&self, desk: &Arc<Desk>, tell: Tell, teller: &Teller) -> Came {
        let asked = Instant::now();
        let _turn = desk.turn.lock().await;
        // Before anything is taken, or one writer would keep it from all others while they wait.
        self.paced(desk).await;
        self.pace.retain_recent();
        desk.photos.anew();
        self.build(desk, self.worker.order(tell, Some(desk.secret)), asked, teller).await
    }

    /// Waits until a writer's folder may be built once more. Not for one who leaves or a server that stops: those would wait
    /// for it too.
    pub(super) async fn paced(&self, desk: &Desk) {
        tokio::select! {
            biased;
            () = desk.photos.stop.cancelled() => {}
            () = self.pace.until_key_ready(&desk.handle) => {}
        }
    }

    /// Builds a folder for whoever has its turn, and says so as soon as the site is live. It is done once that is safe on the
    /// disk.
    pub(super) async fn build(&self, desk: &Arc<Desk>, mut order: Order, asked: Instant, teller: &Teller) -> Came {
        let rank = if order.tells == Tells::Nobody { Rank::Behind } else { desk.need.rank() };
        let _turn = self.bench.turns.turn(rank).await;
        // One may have been closed since they came in.
        if self.closed(desk) {
            teller.say(self.shut(desk).await);
            return Came::Not;
        }
        order.front = tokio::task::block_in_place(|| self.front(&desk.handle));
        let held = tokio::task::block_in_place(|| desk.inbox.held());
        let lasting =
            self.bench.lasts() && self.worker.remembers(&desk.inbox) && desk.need.lasts(held, self.worker.memory);
        let seat = self.seat(desk, desk.need.of(held), lasting).await;
        let start = Instant::now();
        let lost = tokio::task::block_in_place(|| desk.inbox.begin());
        if order.tells == Tells::News && !order.again {
            order.sent = desk.inbox.untold();
        }
        let done = match seat {
            Ok(seat) => self.made(desk, &order, seat, held).await,
            Err(error) => Err(error),
        };
        // Or closed since the build began, which has put their site back then.
        if self.closed(desk) {
            if let Ok(Some((_, seat))) = done {
                seat.clear().await;
            }
            teller.say(self.shut(desk).await);
            return Came::Not;
        }
        match done {
            Ok(None) => {
                desk.inbox.unbuilt(lost);
                teller.say(super::Told::no(
                    "your folder was undone over and over while this was built, so the build of the last undo takes over",
                ));
                Came::Not
            }
            Ok(Some((mut done, seat))) => {
                let live = done.live;
                if live {
                    self.web.believe(&desk.handle);
                    self.dark.lit(&desk.handle);
                    desk.photos.found(std::mem::take(&mut done.wants), held.files);
                } else {
                    self.unbuilt(desk, lost);
                }
                // Refused too, for that is news of their folder. Before the one who asked is told, so that they can tell it from
                // what others send. How the site stands is asked by those who hear this, so that is none.
                if order.tells != Tells::All && !order.again {
                    desk.news.send_modify(|times| *times += 1);
                }
                let (took, waited) = (start.elapsed(), start.duration_since(asked));
                let told = tokio::task::block_in_place(|| self.told(desk, done, order.again, lost, (took, waited)));
                if let Some(told) = told {
                    teller.say(told);
                }
                let short = self.settle(desk, &order, seat, live, held).await;
                // Their domain may have come or gone while this was built, and the build's own note of what waits would
                // have taken that of a change.
                if order.front != tokio::task::block_in_place(|| self.front(&desk.handle)) {
                    self.rebuild(&desk.handle);
                }
                match live {
                    _ if short => Came::Short,
                    true => Came::Live,
                    false => Came::Not,
                }
            }
            Err(error) => {
                desk.need.late(matches!(*error, Error::Slow { .. }));
                self.unbuilt(desk, lost);
                tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a build failed");
                // Little works on a disk that has no byte left, and deleting does not wait for it.
                let short = matches!(*error, Error::Full);
                let full = short || desk.inbox.left().is_ok_and(|left| left == 0);
                teller.say(if full { super::Told::full() } else { super::Told::of(&error) });
                if short { Came::Short } else { Came::Not }
            }
        }
    }

    /// A build came to nothing, and the site is as it was.
    fn unbuilt(&self, desk: &Desk, lost: bool) {
        desk.inbox.unbuilt(lost);
        // One that a power cut may have left is not known to be the last they had.
        if self.web.doubts(&desk.handle) {
            tracing::warn!(handle = %desk.handle, "a site that may show what was deleted is not shown until a build is done");
            return;
        }
        let stood = tokio::task::block_in_place(|| {
            let sight = Sight::of(&self.layout.site(&desk.handle), Boot::now().as_ref())?;
            if sight.is_some_and(|sight| sight.safe()) { desk.inbox.stand() } else { Ok(()) }
        });
        if let Err(error) = stood {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "after a restart a site waits for a build");
        }
    }

    /// Who is ready for the desk, or a new hand, with so much memory.
    pub(super) async fn seat(&self, desk: &Arc<Desk>, bytes: u64, lasting: bool) -> exn::Result<Seat, Error> {
        let bytes = bytes.min(self.worker.memory);
        if let Some(seat) = self.bench.take(desk, bytes).await {
            return Ok(seat);
        }
        let made = *self.made.wait().await;
        let lease = self.bench.lend(bytes).await.ok_or_raise(|| Error::Crash)?;
        let given = Given::of(desk);
        let hand = self.worker.start(&self.job(desk)?, Some(made), lease.bytes().min(self.worker.memory), lasting)?;
        Ok(Seat::new(hand, desk, given, lease))
    }

    pub(super) fn job(&self, desk: &Desk) -> exn::Result<Job, Error> {
        Ok(Job {
            root: self.layout.root().to_owned(),
            name: desk.handle.to_string(),
            folder: self.layout.folder(&desk.handle),
            site: self.layout.site(&desk.handle),
            cache: self.layout.cache(&desk.handle),
            address: self.address(&desk.handle).ok_or_raise(|| Error::Nobody { handle: desk.handle.clone() })?,
            ink: self.domain.clone(),
            room: desk.inbox.most(),
            notes: self.share.notes,
        })
    }
}
