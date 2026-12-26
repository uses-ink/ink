use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;

use model::Filing;
use model::{Batch, Order, Want, Why};
use show::{Line, Tone};
use tokio::task::block_in_place;
use tokio::time::Instant;

use super::Left;
use super::batch::Ended;
use crate::error::Error;
use crate::press::build::Came;
use crate::press::told::Teller;
use crate::press::{Desk, Press, Tell, Told, Worker};
use crate::took::Took;

/// How it went with the pictures of a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rest {
    /// Every one has its copies.
    Done,
    /// The folder changed: they come with the build of that.
    Newer,
    /// The time for them is over: they go on with the next upload.
    Over,
    /// Some stay as they were sent.
    Left,
    /// The server stops.
    Stopped,
    /// The writer is gone, and nobody is there to tell.
    Gone,
}

impl Press {
    /// Has what a site that is live waits for made, and builds it again with them.
    pub(in crate::press) async fn shrink(&self, desk: &Arc<Desk>, tell: Tell, teller: &Teller) {
        let start = Instant::now();
        let _alone = desk.photos.turn().await;
        let end = Instant::now() + self.worker.pictures;
        let rest = self.rounds(desk, tell, teller, end).await.unwrap_or_else(|error| {
            tracing::error!(handle = %desk.handle, error = %Why::of(&error), "pictures could not be shrunk");
            Rest::Left
        });
        let end = match rest {
            Rest::Done => Line::from("your pictures are smaller now")
                .and(Tone::Quiet.say(format!(" in {}", Took(start.elapsed())))),
            Rest::Newer => Tone::Quiet.say("the rest of your pictures come with what you sent since").into(),
            Rest::Over => {
                Tone::Odd.say("the rest of your pictures took too long, and go on with what you send next").into()
            }
            Rest::Left => Tone::Odd.say("some of your pictures stay as large as you sent them").into(),
            Rest::Gone => return,
            Rest::Stopped => Tone::Quiet.say("the rest of your pictures come once this server is back").into(),
        };
        let (report, files) = (String::new(), Filing::default());
        teller.say(Told {
            report,
            end: vec![end],
            took: None,
            live: true,
            lost: false,
            more: false,
            sole: None,
            files,
        });
    }

    async fn rounds(&self, desk: &Arc<Desk>, tell: Tell, teller: &Teller, end: Instant) -> exn::Result<Rest, Error> {
        // Each is for a file or a folder, or for the site, and each round but the last tries as many as a build names: what
        // it says is not to be believed.
        for _ in 0..=(block_in_place(|| desk.inbox.held()).files + 1) / Worker::LATER {
            let Some(Left { wants, sent }) = desk.photos.left() else { break };
            let last = wants.last().map(|want| want.file.clone());
            let over = match self.shrunk(desk, wants.into(), end).await? {
                Ended::Stopped => return Ok(self.stopped()),
                Ended::Over => true,
                _ => false,
            };
            if !over {
                desk.photos.tried(last, sent);
            }
            // As any other build: how often a site is built is not up to what its builds say.
            self.paced(desk).await;
            if desk.photos.stop.is_cancelled() {
                return Ok(self.stopped());
            }
            let asked = Instant::now();
            let _turn = desk.turn.lock().await;
            // What came since may not be whole, and whoever sends it has it built.
            if block_in_place(|| desk.inbox.changed()) {
                return Ok(Rest::Newer);
            }
            let order = self.worker.order(Tell { tells: tell.tells.later(), ..tell }, Some(desk.secret));
            let order = Order { again: true, after: desk.photos.after(), ..order };
            if self.build(desk, order, asked, teller).await != Came::Live {
                return Ok(Rest::Left);
            }
            // With what was done in time.
            if over && !desk.photos.done() {
                return Ok(Rest::Over);
            }
        }
        Ok(if desk.photos.large() == 0 { Rest::Done } else { Rest::Left })
    }

    /// Why no more are to be shrunk.
    fn stopped(&self) -> Rest {
        if self.stop.is_cancelled() { Rest::Stopped } else { Rest::Gone }
    }

    /// Tries all of these, as many at once as there are cores and memory for; other writers have theirs in between. Whether it
    /// was let: done, stopped or over.
    async fn shrunk(&self, desk: &Desk, mut left: VecDeque<Want>, end: Instant) -> exn::Result<Ended, Error> {
        while let Some((wants, cost)) = self.part(&mut left) {
            let threads = NonZeroUsize::new(wants.len()).unwrap_or(NonZeroUsize::MIN);
            let need = self.worker.shrinking(cost, threads.get());
            match self.batch(desk, &Batch::Make(wants.clone()), need, threads, end).await? {
                Ended::Done => {}
                ended @ (Ended::Stopped | Ended::Over) => return Ok(ended),
                // One of them did it. Alone, and with all the memory there may be, it shows which.
                Ended::Broke | Ended::Late => {
                    for want in &wants {
                        if let ended @ (Ended::Stopped | Ended::Over) = self.alone(desk, want, end).await? {
                            return Ok(ended);
                        }
                    }
                }
            }
        }
        Ok(Ended::Done)
    }

    /// Tries one, and notes that it cannot be read when it breaks whoever tries.
    async fn alone(&self, desk: &Desk, want: &Want, end: Instant) -> exn::Result<Ended, Error> {
        let (one, most) = (NonZeroUsize::MIN, self.worker.memory);
        match self.batch(desk, &Batch::Make(vec![want.clone()]), most, one, end).await? {
            Ended::Broke => {
                tracing::warn!(handle = %desk.handle, "what waits breaks whoever makes it, and is left out");
                self.batch(desk, &Batch::Refuse(want.clone()), self.worker.reading(desk.inbox.most()), one, end).await
            }
            // It may be the machine that is slow, so nothing is said of the picture.
            ended => Ok(ended),
        }
    }

    /// The next of these that fit together, and what they cost.
    fn part(&self, left: &mut VecDeque<Want>) -> Option<(Vec<Want>, u64)> {
        let first = left.pop_front()?;
        let mut sum = first.cost;
        let mut wants = vec![first];
        while wants.len() < self.worker.shrinks.get()
            && let Some(want) = left.pop_front_if(|want| {
                self.worker.shrinking(sum.saturating_add(want.cost), wants.len() + 1) < self.worker.memory
            })
        {
            sum = sum.saturating_add(want.cost);
            wants.push(want);
        }
        Some((wants, sum))
    }
}
