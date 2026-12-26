use std::num::{NonZeroU32, NonZeroUsize};
use std::sync::Arc;
use std::time::Duration;

use disk::Room;
use jiff::Timestamp;
use model::{Confine, Handle};
use rand::rngs::SmallRng;
use rand::seq::IndexedRandom as _;
use rand::{RngExt as _, SeedableRng as _};

use super::work::{Act, Answer, Log};
use crate::layout::Layout;
use crate::layout::killed::town::account;
use crate::press::{Desk, Press, Share, Worker};
use crate::web::Web;

/// The real one, but that nothing is built and nobody comes over ssh.
pub struct Server {
    press: Press,
    runtime: tokio::runtime::Runtime,
}

impl Server {
    pub fn new(layout: Layout) -> Self {
        let (one, second) = (NonZeroUsize::MIN, Duration::from_secs(1));
        let worker = Worker {
            program: "nothing is built".into(),
            memory: 1,
            time: second,
            pictures: second,
            threads: one,
            shrinks: one,
            output: 1,
            search: 0,
            confine: Confine::Full,
            cache: 1,
            report: 1,
            remember: 1,
            cards: false,
            clock: || Timestamp::UNIX_EPOCH,
        };
        // So much that nothing is ever trimmed from the history, or turned away.
        let much = NonZeroUsize::new(1 << 20).unwrap();
        let room = Room { files: much.get(), file_bytes: 1 << 20, total_bytes: 1 << 30, changes: much, spare: 0 };
        let share = Share {
            memory: 1 << 30,
            builds: one,
            push: second,
            silence: second,
            pace: NonZeroU32::MAX,
            open: 64,
            repo: 1,
            said: 1,
            notes: 1,
            ready: second,
            nap: second,
        };
        let domain: model::Address = "http://localhost".parse().unwrap();
        let web = Arc::new(Web::new(layout.clone(), domain.clone(), || Timestamp::UNIX_EPOCH, share.pace));
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).build().unwrap();
        Self { press: Press::new(layout, domain, web, worker, room, share), runtime }
    }

    /// Three sessions of each writer, and the builds of their folder.
    pub fn run(&self, writers: &[Handle], log: &Log, random: &mut SmallRng) {
        std::thread::scope(|scope| {
            for who in writers {
                for _ in 0..3 {
                    let mut random = SmallRng::seed_from_u64(random.random());
                    scope.spawn(move || {
                        for _ in 0..6 {
                            let act = Self::act(&mut random);
                            log.does(who, &act, || self.does(who, &act));
                        }
                    });
                }
                scope.spawn(move || {
                    for _ in 0..5 {
                        // No build goes on for who left and came back: it is at the desk there is when it begins.
                        let mut desk = None;
                        log.does(who, &Act::Begin, || match self.press.desk(who) {
                            Ok(there) => Self::done(desk.insert(there), &Act::Begin),
                            Err(error) => (Answer::Failed, format!("{error:?}")),
                        });
                        std::thread::sleep(Duration::from_micros(200));
                        if let Some(desk) = desk {
                            log.does(who, &Act::Built, || Self::done(&desk, &Act::Built));
                        }
                        std::thread::sleep(Duration::from_micros(200));
                    }
                });
            }
        });
    }

    fn act(random: &mut SmallRng) -> Act {
        let path = |random: &mut SmallRng| (*["a.md", "b.md", "c.md"].choose(random).unwrap()).to_owned();
        match random.random_range(0..40) {
            0 => Act::Leave,
            1..18 => Act::Send { path: path(random), text: random.random::<u32>().to_string() },
            18..23 => Act::Remove { path: path(random) },
            23..29 => Act::Move { from: path(random), to: format!("{}.md", random.random_range(0..3)) },
            _ => Act::Undo { steps: random.random_range(1..4) },
        }
    }

    /// As a session does: at the desk there is by now.
    fn does(&self, who: &Handle, act: &Act) -> (Answer, String) {
        let desk = match self.press.desk(who) {
            Ok(desk) => desk,
            Err(error) => return (Answer::Failed, format!("{error:?}")),
        };
        if *act != Act::Leave {
            return Self::done(&desk, act);
        }
        match self.runtime.block_on(self.press.leave(&desk, &account(who))) {
            Ok(left) => (if left { Answer::Done } else { Answer::Busy }, String::new()),
            Err(error) if matches!(*error, crate::Error::Stranger) => (Answer::Keyless, String::new()),
            Err(error) => (Answer::Failed, format!("{error:?}")),
        }
    }

    fn done(desk: &Desk, act: &Act) -> (Answer, String) {
        let at = |path: &str| path.parse::<model::Path>().unwrap();
        let done = match act {
            Act::Send { path, text } => desk.inbox.draft(&at(path)).and_then(|mut draft| {
                draft.write(0, text.as_bytes())?;
                draft.keep()
            }),
            Act::Remove { path } => desk.inbox.remove(&at(path)),
            Act::Move { from, to } => desk.inbox.rename(&at(from), &at(to), true),
            Act::Undo { steps } => match desk.inbox.undo(NonZeroUsize::new(*steps).unwrap()) {
                Ok(false) => return (Answer::Nothing, String::new()),
                done => done.map(drop),
            },
            Act::Begin => {
                let _ = desk.inbox.begin();
                Ok(())
            }
            Act::Built => desk.inbox.built(),
            Act::Leave | Act::Close | Act::Delete | Act::Reopen => unreachable!("no session does {act:?}"),
        };
        match done {
            Ok(()) => (Answer::Done, String::new()),
            Err(error) => {
                let answer = match *error {
                    disk::Error::Same { .. } => Answer::Same,
                    disk::Error::Missing { .. } => Answer::Missing,
                    _ => Answer::Failed,
                };
                (answer, format!("{error:?}"))
            }
        }
    }
}
