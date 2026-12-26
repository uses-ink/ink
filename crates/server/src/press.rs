mod ahead;
mod bench;
mod build;
mod dark;
mod desk;
mod ending;
mod front;
mod full;
#[cfg(feature = "fuzz")]
pub(crate) mod fuzz;
mod hand;
mod lane;
mod leave;
mod ledger;
pub(crate) mod made;
mod mend;
mod need;
mod photos;
mod push;
mod resume;
mod retry;
mod settle;
mod short;
mod told;
mod worker;

use std::collections::BTreeMap;
use std::num::{NonZeroU32, NonZeroUsize};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use disk::Room;
use governor::{DefaultKeyedRateLimiter, Quota, RateLimiter};
use jiff::Timestamp;
use jiff::civil::DateTime;
use model::{Absolute, Address, Handle, Route, Why};
use tokio::sync::{Notify, Semaphore, SetOnce};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::Instrument as _;

use crate::error::Error;
use crate::layout::Layout;
use crate::reads::Count;
use crate::web::Web;
use crate::writers::Writers;
use bench::Bench;
use build::Came;
use dark::Dark;
pub use desk::Desk;
use desk::Setup;
pub use lane::{Lane, Pass};
use ledger::Ledger;
use made::Made;
pub use made::Program;
pub use told::{Tell, Telling, Told};
pub use worker::Worker;

/// Turns writers' folders into their sites: one build of a folder at a time, and only so many at once.
#[derive(Debug)]
pub struct Press {
    layout: Layout,
    writers: Writers,
    domain: Address,
    web: Arc<Web>,
    worker: Worker,
    /// What it makes sites by, once that is read; builds wait for it.
    made: SetOnce<Made>,
    room: Room,
    share: Share,
    /// The memory for each build, or push that is read. A push gets some once all of it is there: a slow sender holds up
    /// nobody.
    bench: Arc<Bench>,
    /// The cores pictures are shrunk on, a thread on each, for all writers together: a system that lets the server have
    /// only so many threads would otherwise refuse them.
    cores: Semaphore,
    /// How often each writer's folder is built.
    pace: DefaultKeyedRateLimiter<Handle>,
    setups: Mutex<BTreeMap<Handle, Arc<Setup>>>,
    work: TaskTracker,
    /// Cancelled when what can wait for the next start is to stop.
    stop: CancellationToken,
    /// Told when it changes which post is due next.
    ahead: Notify,
    /// What is tried again though nobody sends anything.
    dark: Dark,
}

/// How much of the server the press may give, to all writers and to each.
#[derive(Debug, Clone, Copy)]
pub struct Share {
    /// How many bytes of memory all builds and pushes may take together.
    pub memory: u64,
    /// How many folders are built, or pushes read, at once.
    pub builds: NonZeroUsize,
    /// The longest one push may take to come in.
    pub push: Duration,
    /// How long an upload may wait on a silent client before a newer one of the same writer takes over.
    pub silence: Duration,
    /// How many times a minute one writer's folder is built. More wait.
    pub pace: NonZeroU32,
    /// The most files one writer may have open, over all their sessions.
    pub open: usize,
    /// The most bytes all pushes of a writer may take together.
    pub repo: u64,
    /// The most bytes a client may say beside its files in one upload.
    pub said: usize,
    /// The most notes a writer is shown on one upload, and on one build.
    pub notes: usize,
    /// How long a build stays in memory for the next one of the same writer; it gives way to anyone who needs its memory.
    pub ready: Duration,
    /// How long it sleeps at most between looks at what is due: a machine that was suspended, or whose clock was set, is
    /// late by no more, and neither is what the host made due with another command.
    pub nap: Duration,
}

impl Share {
    /// The usual [`nap`](Self::nap).
    pub const NAP: Duration = Duration::from_mins(1);

    /// The most memory one build may take, of so many bytes for all: what is left is for small ones.
    #[must_use]
    pub const fn most(memory: u64) -> u64 {
        Ledger::long(memory)
    }
}

impl Press {
    /// A press for the folders in `layout`, each with `room`, whose sites live under `domain` and are read from
    /// `web`. It runs `worker`, and gives each writer their `share`.
    #[must_use]
    pub fn new(layout: Layout, domain: Address, web: Arc<Web>, worker: Worker, room: Room, share: Share) -> Self {
        Self {
            writers: Writers::new(layout.clone()),
            layout,
            domain,
            web,
            cores: Semaphore::new(worker.shrinks.get()),
            worker,
            made: SetOnce::new(),
            room,
            share,
            bench: Arc::new(Bench::new(share.memory, share.builds, share.ready)),
            pace: RateLimiter::keyed(Quota::per_minute(share.pace)),
            setups: Mutex::default(),
            work: TaskTracker::new(),
            stop: CancellationToken::new(),
            ahead: Notify::new(),
            dark: Dark::default(),
        }
    }

    /// Shuts the folder of a writer who is gone since: from outside this server, so that no session of theirs heard.
    pub fn ask(&self, handle: &Handle) {
        if let Err(error) = self.desk(handle) {
            tracing::debug!(%handle, error = %Why::of(&error), "a session goes on that may change nothing");
        }
    }

    /// What each writer may have.
    #[must_use]
    pub fn share(&self) -> Share {
        self.share
    }

    /// Where ink itself is, and every site under it.
    #[must_use]
    pub fn domain(&self) -> &Address {
        &self.domain
    }

    /// Where the docs are.
    #[must_use]
    pub fn docs(&self) -> Absolute {
        self.domain.at(&home::Home::docs())
    }

    /// Where a writer's site is.
    #[must_use]
    pub fn address(&self, handle: &Handle) -> Option<Address> {
        self.domain.under(handle)
    }

    /// What time it is.
    pub(crate) fn now(&self) -> Timestamp {
        (self.worker.clock)()
    }

    /// How often a writer's pages were read up to now, and when that is, in UTC. Addresses that lead somewhere again are
    /// lost no more.
    ///
    /// # Errors
    /// When that cannot be read.
    pub(crate) fn reads(&self, handle: &Handle) -> exn::Result<(Count, DateTime), Error> {
        let mut count = self.web.reads.of(handle)?;
        count.found(|route| self.web.has(handle, route));
        Ok((count, self.web.reads.now()))
    }

    /// Whether a writer's site has something there.
    pub(crate) fn has(&self, handle: &Handle, route: &Route) -> bool {
        self.web.has(handle, route)
    }

    /// What answers those who read, and gives those who search their turn.
    pub(crate) fn web(&self) -> &Web {
        &self.web
    }

    /// Runs work that is to be done before the server stops.
    pub fn spawn<T: Send + 'static>(&self, work: impl Future<Output = T> + Send + 'static) -> JoinHandle<T> {
        self.work.spawn(work.in_current_span())
    }

    /// Leaves what can wait to the next start, as pictures do, and holds up no build any more for how often a writer may have one.
    pub fn halt(&self) {
        self.stop.cancel();
    }

    /// Waits for the work there is, but no longer than `most`: a build cut off then leaves the site as it was.
    pub async fn finish(&self, most: Duration) {
        self.work.close();
        if tokio::time::timeout(most, self.work.wait()).await.is_err() {
            tracing::warn!(left = self.work.len(), "stopped before all work was done");
        }
    }

    /// Builds the writer's folder as it is now, and then has its pictures shrunk. It goes on when the caller stops
    /// listening: files that were sent get published even if the connection is gone. `tell` says how it is told.
    pub fn publish(self: &Arc<Self>, desk: &Arc<Desk>, tell: Tell) -> Telling {
        let (press, desk) = (Arc::clone(self), Arc::clone(desk));
        let (teller, telling) = Telling::new();
        self.spawn(async move {
            let mut came = press.first(&desk, tell, &teller).await;
            if came == Came::Short && press.room_again(&desk).await {
                came = press.first(&desk, tell, &teller).await;
            }
            if came == Came::Live && !desk.photos.done() {
                press.shrink(&desk, tell, &teller).await;
            }
        });
        telling
    }
}
