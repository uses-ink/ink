//! A server's press over the folder of a target, whose builds run only where `INK_BUILDER` names an `ink-server`.

use std::num::{NonZeroU32, NonZeroUsize};
use std::sync::Arc;
use std::time::Duration;

use ink_server::{Layout, Press, Program, Share, Web, Worker};
use model::{Address, Confine};

use super::within::{ROOM, Within};

#[expect(clippy::disallowed_methods, reason = "whoever runs a target says which builder it has, if any")]
pub fn of(within: &Within) -> Arc<Press> {
    let layout = Layout::new(within.path("ink"));
    let domain: Address = "https://uses.ink".parse().unwrap();
    let web = Arc::new(Web::new(layout.clone(), domain.clone(), || jiff::Timestamp::UNIX_EPOCH, NonZeroU32::MAX));
    let worker = Worker {
        program: std::env::var("INK_BUILDER").map_or_else(|_| "/bin/false".into(), Into::into),
        memory: 1 << 28,
        time: Duration::from_secs(5),
        pictures: Duration::from_secs(5),
        threads: NonZeroUsize::MIN,
        shrinks: NonZeroUsize::MIN,
        output: 1 << 20,
        search: 1 << 20,
        cache: 1 << 20,
        report: 1 << 12,
        confine: Confine::Full,
        remember: 1 << 20,
        cards: false,
        clock: || jiff::Timestamp::UNIX_EPOCH,
    };
    let share = Share {
        memory: 1 << 30,
        builds: NonZeroUsize::MIN,
        push: Duration::from_secs(1),
        silence: Duration::from_secs(1),
        pace: NonZeroU32::MAX,
        open: 4,
        repo: 1 << 20,
        said: 4096,
        notes: 9,
        ready: Duration::from_secs(1),
        nap: Duration::from_secs(1),
    };
    let maker = Program { path: worker.program.clone(), hash: model::Hash::of(b"fuzz") };
    let press = Press::new(layout, domain, web, worker, ROOM, share);
    press.identify(&maker);
    Arc::new(press)
}
