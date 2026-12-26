use disk::{Inbox, Room};

use super::Worker;

/// How much memory it may take, and for what.
impl Worker {
    /// What the program takes for itself.
    const OWN: u64 = 32 << 20;
    /// What the stack of a thread counts for.
    const STACK: u64 = 2 << 20;

    /// The most memory it takes to shrink pictures of this `cost` on so many threads.
    pub(in crate::press) fn shrinking(&self, cost: u64, threads: usize) -> u64 {
        Self::OWN.saturating_add(Self::STACK.saturating_mul(threads as u64)).saturating_add(cost).min(self.memory)
    }

    /// The most memory it takes to read a push for a folder with this `room`: a file, what it was before, and how they differ.
    pub(in crate::press) fn reading(&self, room: Room) -> u64 {
        Self::OWN.saturating_add(room.file_bytes.saturating_mul(3)).min(self.memory)
    }

    /// The most memory for one picture: what is left when it is shrunk alone, and at least half in a small lease.
    pub(super) fn picture(&self, room: Room) -> u64 {
        let rest = Self::OWN + Self::STACK;
        self.memory.saturating_sub(rest.saturating_add(room.file_bytes)).max(self.memory / 2)
    }

    /// Whether a folder is small enough for its builder to hold on to all of it.
    pub(in crate::press) fn remembers(&self, inbox: &Inbox) -> bool {
        inbox.held().bytes <= self.remember
    }
}
