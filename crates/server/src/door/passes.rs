use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use model::{Handle, Hash};
use tokio::time::Instant;

use crate::keys::Account;
use crate::writers::{Pass, Since};

/// The words that wait for a device to sign in with them, one for each writer at most, by the hash of each.
#[derive(Debug, Default)]
pub(super) struct Passes(Mutex<BTreeMap<Hash, Held>>);

/// What a word stands for.
#[derive(Debug, Clone)]
pub(super) struct Held {
    /// The writer, and the computer they were on when they asked for it.
    pub maker: Account,
    /// What made that computer theirs then.
    pub since: Since,
    until: Instant,
}

impl Passes {
    /// Keeps a new word for `life`, which ends the one its writer had before.
    pub fn keep(&self, pass: &Pass, maker: Account, since: Since, life: Duration) {
        let (now, handle) = (Instant::now(), maker.handle.clone());
        let mut all = self.all();
        all.retain(|_, held| held.maker.handle != handle && held.until > now);
        all.insert(pass.hash(), Held { maker, since, until: now + life });
    }

    /// What a word stands for, while it is good.
    pub fn held(&self, pass: &Pass) -> Option<Held> {
        self.all().get(&pass.hash()).filter(|held| held.until > Instant::now()).cloned()
    }

    /// Ends the word of a writer.
    pub fn end(&self, writer: &Handle) {
        self.all().retain(|_, held| held.maker.handle != *writer);
    }

    fn all(&self) -> MutexGuard<'_, BTreeMap<Hash, Held>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
