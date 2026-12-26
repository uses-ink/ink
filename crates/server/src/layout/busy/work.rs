use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use camino::Utf8Path;
use jiff::Timestamp;
use model::Handle;
use rand::rngs::SmallRng;
use rand::seq::IndexedRandom as _;
use rand::{RngExt as _, SeedableRng as _};
use rustix::process::{Signal, getpid, kill_process};
use serde::{Deserialize, Serialize};

use super::server::Server;
use crate::layout::Layout;
use crate::layout::killed::town::account;
use crate::writers::Writers;

/// One thing that is done to a writer's folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Act {
    Send {
        path: String,
        text: String,
    },
    Remove {
        path: String,
    },
    Move {
        from: String,
        to: String,
    },
    Undo {
        steps: usize,
    },
    /// A build reads the folder from here on.
    Begin,
    /// It is done.
    Built,
    Leave,
    Close,
    Delete,
    Reopen,
}

/// How it went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    Done,
    /// There was nothing to go back to.
    Nothing,
    /// What it would go back to is there already.
    Same,
    /// What it is about is not there.
    Missing,
    /// It is not to be done to someone who is here.
    Here,
    /// Their key went when they left, and the host has not added it again.
    Keyless,
    /// Another session does it already.
    Busy,
    /// Any other error, which only one who is gone or on their way may meet.
    Failed,
}

/// What a side writes down: first of all that it is there, and of each act that it begins and how it ended.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Line {
    Ready,
    Begun { who: String, id: String, act: Act },
    Ended { who: String, id: String, answer: Answer, why: String },
}

impl Line {
    pub fn who(&self) -> Option<&str> {
        match self {
            Self::Ready => None,
            Self::Begun { who, .. } | Self::Ended { who, .. } => Some(who),
        }
    }
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ready => f.write_str("ready"),
            Self::Begun { id, act, .. } => write!(f, "{id:>9} {act:?}"),
            Self::Ended { id, answer, why, .. } => write!(f, "{id:>9} is {answer:?} {why}"),
        }
    }
}

/// One of the two programs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::AsRefStr, strum::EnumString)]
pub enum Side {
    /// The server, with several sessions of each writer.
    Server,
    /// The host's commands.
    Host,
}

/// What a program writes down what it does with.
pub struct Log {
    file: File,
    side: Side,
    next: AtomicUsize,
}

impl Log {
    /// In one call, so that the lines of both programs are in the order in which they came. One that a kill cut off ends where
    /// the next begins.
    fn line(&self, line: &Line) {
        let text = format!("\n{}\n", serde_json::to_string(line).unwrap());
        (&self.file).write_all(text.as_bytes()).unwrap();
    }

    /// Runs this, and writes down that it begins and how it ended.
    pub fn does(&self, who: &Handle, act: &Act, run: impl FnOnce() -> (Answer, String)) {
        let id = format!("{}-{}", self.side.as_ref(), self.next.fetch_add(1, Ordering::Relaxed));
        self.line(&Line::Begun { who: who.to_string(), id: id.clone(), act: act.clone() });
        let (answer, why) = run();
        self.line(&Line::Ended { who: who.to_string(), id, answer, why });
    }
}

impl Side {
    /// Does what `seed` says, and kills this process on the way or not.
    pub fn run(self, layout: Layout, log: &Utf8Path, seed: u64) {
        let file = OpenOptions::new().append(true).open(log).unwrap();
        let mut random = SmallRng::seed_from_u64(seed ^ self as u64);
        let there = Log { file, side: self, next: AtomicUsize::new(0) };
        there.line(&Line::Ready);
        while std::fs::read_to_string(log).unwrap().matches("Ready").count() < 2 {
            std::thread::yield_now();
        }
        let die = Duration::from_micros(random.random_range(0..12_000));
        std::thread::spawn(move || {
            std::thread::sleep(die);
            kill_process(getpid(), Signal::KILL).unwrap();
        });
        let writers = ["wren", "robin"].map(|who| who.parse::<Handle>().unwrap());
        match self {
            Self::Server => Server::new(layout).run(&writers, &there, &mut random),
            Self::Host => {
                let host = Writers::new(layout);
                for _ in 0..8 {
                    let who = writers.choose(&mut random).unwrap();
                    let act = [Act::Close, Act::Delete, Act::Reopen, Act::Reopen].choose(&mut random).unwrap().clone();
                    there.does(who, &act, || {
                        let done = match act {
                            Act::Close => host.close(who).map(drop),
                            Act::Delete => host.delete(who).map(drop),
                            _ => host.reopen(who, Timestamp::UNIX_EPOCH).map(|_| {
                                // It is there still for who was closed, or never left.
                                let _ = host.admit(&account(who));
                            }),
                        };
                        match done {
                            Ok(()) => (Answer::Done, String::new()),
                            Err(error) if matches!(*error, crate::Error::Open { .. }) => (Answer::Here, String::new()),
                            Err(error) => (Answer::Failed, format!("{error:?}")),
                        }
                    });
                    std::thread::sleep(Duration::from_micros(random.random_range(0..1_500)));
                }
            }
        }
    }
}
