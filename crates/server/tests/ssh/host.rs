//! What the host of a town allows.

use std::num::{NonZeroU32, NonZeroUsize};
use std::time::Duration;

use camino::Utf8PathBuf;
use disk::{Lock, Room};
use ink_server::{Allowance, Pace, Share, Terms, Worker};
use jiff::Timestamp;
use model::Confine;

use crate::domain::Zone;

/// All a host may set, for a test to change.
pub struct Host {
    pub worker: Worker,
    pub room: Room,
    pub pace: Pace,
    pub share: Share,
    pub terms: Terms,
    /// The DNS writers' domains are proven by; none when they may have none.
    pub dns: Option<Zone>,
    /// How much searches may take; none when nothing is searched.
    pub searches: Option<Allowance>,
    /// How long a writer's folder is waited for.
    pub lock: Lock,
}

impl Host {
    /// One that is in the way of nobody who behaves.
    pub fn new() -> Self {
        let program = Utf8PathBuf::from(env!("CARGO_BIN_EXE_ink-server"));
        let (memory, time) = (1 << 30, Duration::from_secs(4));
        let two = NonZeroUsize::new(2).unwrap();
        let worker = Worker {
            program,
            memory,
            time,
            pictures: time,
            threads: two,
            shrinks: two,
            output: 1 << 26,
            search: 1 << 20,
            cache: 1 << 26,
            report: 1 << 16,
            confine: Confine::Full,
            remember: memory / 8,
            cards: false,
            clock: || Timestamp::MAX,
        };
        let room = Room {
            files: 50,
            file_bytes: 100_000,
            total_bytes: 1_000_000,
            changes: NonZeroUsize::new(5).unwrap(),
            spare: 0,
        };
        let second = Duration::from_secs(1);
        let share = Share {
            memory: 3 << 29,
            builds: two,
            push: second * 60,
            silence: second * 9,
            pace: NonZeroU32::MAX,
            open: 64,
            repo: 300_000,
            said: 100_000,
            notes: 20,
            ready: second * 9,
            nap: second / 10,
        };
        let pace = Pace {
            // A client that is gone keeps its seat until the server has seen it go, which takes longer on a busy machine.
            connections: 99,
            each: 99,
            arrivals: NonZeroU32::MAX,
            guests: 9,
            guests_each: 9,
            channels: 8,
            keys: 20,
            greeting: second * 4,
            joining: second * 9,
            idle: second * 9,
            settle: second / 10,
            stop: second,
            quiet: second / 2,
        };
        let terms = Terms {
            tries: NonZeroU32::MAX,
            gifts: 2,
            names: 10,
            keys: 2,
            contact: Some("mailto:hi@host.test".parse().unwrap()),
        };
        Self { worker, room, pace, share, terms, dns: None, searches: None, lock: disk::Places::WAIT }
    }
}
