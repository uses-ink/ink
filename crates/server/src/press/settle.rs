use std::sync::Arc;
use std::time::Duration;

use disk::Held;
use jiff::Timestamp;
use model::{Filing, Handle, Order, Route, Size, Sole, Visible, Why};
use show::glyph;
use show::{Line, Tone};

use super::bench::Seat;
use super::hand::{Done, Settled};
use super::{Desk, Press, Told};
use crate::error::Error;
use crate::front::State;
use crate::took::{Took, ms};

impl Press {
    /// What a writer is told of a build that ended by itself, if there is anything: one for the pictures alone may say
    /// nothing new.
    pub(super) fn told(
        &self,
        desk: &Desk,
        mut done: Done,
        again: bool,
        lost: bool,
        (took, waited): (Duration, Duration),
    ) -> Option<Told> {
        if done.live {
            self.expect(desk, &mut done.report, done.next);
        }
        let (took_ms, waited_ms, wants) = (ms(took), ms(waited), desk.photos.large());
        tracing::info!(handle = %desk.handle, live = done.live, took_ms, waited_ms, wants, "built");
        let lost = lost && done.live;
        if again && done.live {
            return (!done.report.is_empty()).then_some(Told {
                report: done.report,
                end: Vec::new(),
                live: true,
                lost,
                more: true,
                sole: None,
                files: Filing::default(),
            });
        }
        let more = done.live && desk.photos.telling();
        let end = match (self.shown(&desk.handle).filter(|_| done.live), &done.sole) {
            // The address of the site would read as if it were there.
            (Some(_), Some(Sole::Off(path))) => {
                let name = Visible::line(path.as_str());
                vec![Line::from(Tone::Bad.say(glyph::WRONG)).and(format!(" {name} is not on your site"))]
            }
            // The report has said what to do about it, at its end.
            (Some(_), Some(Sole::Key(_))) => Vec::new(),
            (Some(address), sole) => {
                let route =
                    if let Some(Sole::At(route) | Sole::Draft(route)) = sole { route.clone() } else { Route::home() };
                let home = address.at(&route);
                let site = Tone::Ink.say(home.to_string()).to(home);
                let site = Line::from(site).and(Tone::Quiet.say(format!(" in {}", Took(took))));
                std::iter::once(site).chain(desk.photos.waiting()).collect()
            }
            (None, _) => vec![Tone::Odd.say("your site is as it was").into()],
        };
        let end = end.into_iter().chain(Self::past(desk)).chain(self.quiet(&desk.handle)).collect();
        Some(Told { report: done.report, end, live: done.live, lost, more, sole: done.sole, files: done.files })
    }

    /// What a writer is told whose folder holds more than it may, which the host has made smaller.
    fn past(desk: &Desk) -> Option<Line> {
        let (held, room) = (desk.inbox.held(), desk.inbox.room());
        let said = format!(
            "your folder holds {} in {} files and folders, and may hold {} in {}. it goes on your site as it is, but \
             cannot grow: delete something to add more",
            Size(held.bytes),
            held.files,
            Size(room.total_bytes),
            room.files
        );
        held.past(room).then(|| Tone::Odd.say(said).into())
    }

    /// That their own domain went quiet, which they may hear nowhere else.
    fn quiet(&self, handle: &Handle) -> Option<Line> {
        let tie = tokio::task::block_in_place(|| self.proof()?.fronts.book(handle).ok()?.tie)?;
        (tie.state == State::Quiet).then(|| {
            let says = format!("{} stopped pointing here. domain says why", tie.name.shown());
            Line::from(Tone::Odd.say(says))
        })
    }

    /// Keeps when the next post that waits is due, and says so in the report when that fails.
    fn expect(&self, desk: &Desk, report: &mut String, next: Option<Timestamp>) {
        if let Err(error) = tokio::task::block_in_place(|| self.await_next(&desk.handle, next)) {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a post that waits will not come by itself");
            if next.is_some() {
                report.push_str("a post that waits will not come by itself: send anything on its day\n");
            }
        }
    }

    /// Waits until a site that is `live` is safe on the disk, and notes what a folder that `held` so much took. Until then the
    /// folder stays due, so a power cut has it built again. So does one that failed, for the site is not what the folder says,
    /// and one with pictures to shrink. A builder that dies before that is done has the folder built once more, as one
    /// that dies sooner does.
    pub(super) async fn settle(&self, desk: &Arc<Desk>, order: &Order, mut seat: Seat, live: bool, held: Held) {
        let handle = &desk.handle;
        let (safe, seat) = match seat.hand.settled().await {
            Ok(settled) => (Self::safe(desk, settled), Some(seat)),
            Err(error) => {
                let again = self.worth(desk, &seat, held, &error);
                seat.clear().await;
                let lost = "a site is live, and may not outlast a power cut";
                if again {
                    tracing::warn!(%handle, error = %Why::of(&error), "a build died once its site was live, and starts anew with more memory");
                    let anew = self.anew(desk, order).await;
                    // Or closed since, which has put their site back.
                    if self.shut(desk).await.is_some() {
                        if let Ok((_, seat)) = anew {
                            seat.clear().await;
                        }
                        return;
                    }
                    match anew {
                        Ok((settled, seat)) => (Self::safe(desk, settled), Some(seat)),
                        Err(error) => {
                            tracing::error!(%handle, error = %Why::of(&error), "{lost}");
                            (false, None)
                        }
                    }
                } else {
                    tracing::error!(%handle, error = %Why::of(&error), "{lost}");
                    (false, None)
                }
            }
        };
        if live && safe && desk.photos.done() {
            Self::built(desk);
        }
        let Some(seat) = seat else { return };
        if let Some(usage) = seat.hand.usage() {
            tracing::debug!(%handle, peak = usage.peak, lease = seat.bytes(), "what a build took");
            desk.need.learn(usage.peak, held);
        }
        if safe && seat.hand.lasting && self.worker.remembers(&desk.inbox) {
            self.bench.keep(seat).await;
        } else {
            seat.clear().await;
        }
    }

    /// Builds once more, with a builder that knows nothing and has all it may, and waits until it is done with all of it.
    async fn anew(&self, desk: &Arc<Desk>, order: &Order) -> exn::Result<(Settled, Seat), Error> {
        let mut seat = self.seat(desk, self.worker.memory, false).await?;
        let done = match seat.hand.build(order).await {
            // One that is refused now is not the folder that went live.
            Ok(done) => seat.hand.settled().await.map(|settled| Settled { safe: settled.safe && done.live, ..settled }),
            Err(error) => Err(error),
        };
        match done {
            Ok(settled) => Ok((settled, seat)),
            Err(error) => {
                seat.clear().await;
                Err(error)
            }
        }
    }

    /// Whether the site is safe on the disk, once what was left undone is in the log.
    fn safe(desk: &Desk, Settled { safe, trouble }: Settled) -> bool {
        if let Some(trouble) = trouble {
            tracing::error!(handle = %desk.handle, safe, trouble, "a build left something undone");
        }
        safe
    }

    fn built(desk: &Desk) {
        if let Err(error) = tokio::task::block_in_place(|| desk.inbox.built()) {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "a site will be built again");
        }
    }

    /// Takes down the site of a writer the host closed, and what they are told then.
    pub(super) async fn shut(&self, desk: &Desk) -> Option<Told> {
        let handle = &desk.handle;
        let writers = &self.writers;
        let shut = tokio::task::block_in_place(|| {
            let closed = writers.closed(handle)?;
            if closed {
                // Sessions they had open take nothing more either.
                desk.shut();
                writers.finish(handle)?;
                self.web.forget(handle);
            }
            Ok::<_, exn::Exn<Error>>(closed)
        });
        match shut {
            Ok(false) => None,
            Ok(true) => {
                self.bench.dismiss(handle).await;
                Some(Told::no("this site is closed"))
            }
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "whether a writer is closed is not known");
                Some(Told::sorry())
            }
        }
    }
}
