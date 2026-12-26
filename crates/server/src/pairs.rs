use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use model::Handle;
use ssh_key::rand_core::CryptoRng;
use tokio::sync::oneshot::{Receiver, Sender, channel};

use crate::keys::Account;
use crate::writers::Code;

/// Those who say they are a writer already, each with a key they have proven, until that writer says so too from a
/// computer that is in.
#[derive(Debug, Default)]
pub struct Pairs {
    waiting: Mutex<BTreeMap<Code, (Account, Sender<()>)>>,
}

/// One who waits; gone from the list once dropped.
#[derive(Debug)]
pub struct Wait {
    pairs: Arc<Pairs>,
    /// What the writer is to type.
    pub code: Code,
    /// Comes once the key is theirs, and fails once it cannot be.
    pub told: Receiver<()>,
}

impl Pairs {
    /// Lets someone wait for the writer they say they are; `None` when no words can be made.
    pub fn wait(self: &Arc<Self>, account: Account, random: &mut impl CryptoRng) -> Option<Wait> {
        let mut waiting = self.waiting();
        let code = loop {
            let code = Code::random(random)?;
            if !waiting.contains_key(&code) {
                break code;
            }
        };
        let (tell, told) = channel();
        waiting.insert(code.clone(), (account, tell));
        Some(Wait { pairs: Arc::clone(self), code, told })
    }

    /// Who waits for this writer under that code, and how to tell them that they are in; dropped, it tells them that
    /// they are not. From then on they no longer wait.
    pub fn take(&self, handle: &Handle, code: &Code) -> Option<(Account, Sender<()>)> {
        let mut waiting = self.waiting();
        let theirs = waiting.get(code).is_some_and(|(account, _)| account.handle == *handle);
        if theirs { waiting.remove(code) } else { None }
    }

    fn waiting(&self) -> MutexGuard<'_, BTreeMap<Code, (Account, Sender<()>)>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Wait {
    fn drop(&mut self) {
        // Closed first, to tell this one from another who was given the same words since.
        self.told.close();
        let mut waiting = self.pairs.waiting();
        if waiting.get(&self.code).is_some_and(|(_, tell)| tell.is_closed()) {
            waiting.remove(&self.code);
        }
    }
}
