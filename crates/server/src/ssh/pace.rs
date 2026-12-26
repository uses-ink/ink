use std::num::NonZeroU32;
use std::time::Duration;

/// How long the ssh server waits for things, and how much it takes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pace {
    /// The most connections at once.
    pub connections: usize,
    /// The most connections at once from one address.
    pub each: usize,
    /// How many connections a minute may come from one address.
    pub arrivals: NonZeroU32,
    /// The most strangers signing up at once.
    pub guests: usize,
    /// The most of them from one address.
    pub guests_each: usize,
    /// How many channels one connection may have open: `sshfs` and shared connections use a few.
    pub channels: usize,
    /// How many keys someone may show.
    pub keys: usize,
    /// How long someone has to show their key.
    pub greeting: Duration,
    /// How long a stranger who showed a key has to sign up.
    pub joining: Duration,
    /// How long a connection may say nothing, and a file being sent may stand still.
    pub idle: Duration,
    /// How long a folder being edited over a connection that stays open must be quiet before it is built.
    pub settle: Duration,
    /// How long those connected when the server stops have to finish, and then the builds.
    pub stop: Duration,
    /// How long one of them with nothing under way must ask for nothing to be hung up on: longer than a client on the other
    /// side of the world takes from one file to the next.
    pub quiet: Duration,
}
