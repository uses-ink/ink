use jiff::Timestamp;
use model::Front;
use serde::{Deserialize, Serialize};

use super::Found;

/// What is kept of one writer's domains.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// The name they have, or wait for when they have none.
    pub tie: Option<Tie>,
    /// Another they asked for while the first is served. It takes that one's place once it is proven.
    pub next: Option<Tie>,
    /// The names that were served for them of late, each of which cost a certificate.
    pub served: Vec<Served>,
}

/// A name and the writer who wants their site there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tie {
    /// The name.
    pub name: Front,
    /// How it stands.
    pub state: State,
    /// When it was asked for, served or taken: whichever came last.
    pub since: Timestamp,
    /// Since when the looks at it have been wrong, when they are.
    pub wrong: Option<Timestamp>,
    /// What the last look that told something found, when that was not right.
    pub found: Option<Found>,
    /// Whether [its twin](Front::twin) leads here too, and is sent to it.
    pub twin: bool,
}

/// How a name stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, strum::Display)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum State {
    /// Asked for, and not proven yet.
    Waiting,
    /// Proven, and served.
    Live,
    /// Was served, and its proof failed for too long: kept a while for its writer.
    Quiet,
    /// The host took it: kept a while so that its writer is told.
    Taken,
}

/// A name that was served, and since when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Served {
    /// The name.
    pub name: Front,
    /// When.
    pub at: Timestamp,
}

impl Book {
    /// Whether a name is served for them, itself or as [the twin](Front::twin) of one: a file in the folder of names
    /// that says so and is not of these is nobody's.
    pub(super) fn serves(&self, name: &Front) -> bool {
        let live = self.tie.as_ref().filter(|tie| tie.state == State::Live);
        live.is_some_and(|tie| tie.name == *name || tie.twin && tie.name.twin().as_ref() == Some(name))
    }
}

impl Tie {
    /// What is said of one that [stopped](State::Quiet) leading here.
    pub(crate) const QUIET: &str = "stopped pointing here";

    /// What became of one that is not as it should be, after its name; `None` for one that is served and right, or
    /// still waited for.
    pub(crate) fn trouble(&self) -> Option<&'static str> {
        match self.state {
            _ if self.found == Some(Found::Off) => Some("is switched off here"),
            State::Quiet => Some(Self::QUIET),
            State::Live if self.wrong.is_some() => Some("no longer points here"),
            State::Taken => Some("was taken back"),
            State::Live | State::Waiting => None,
        }
    }

    /// One that was just asked for.
    #[must_use]
    pub fn new(name: Front, now: Timestamp) -> Self {
        Self { name, state: State::Waiting, since: now, wrong: None, found: None, twin: false }
    }

    /// Stops it for as long as the host has its kind switched off. It is kept, and has to be proven anew.
    pub(crate) fn rest(&mut self, now: Timestamp) {
        if self.found != Some(Found::Off) {
            self.since = now;
        }
        if self.state == State::Live {
            self.state = State::Quiet;
        }
        (self.wrong, self.found, self.twin) = (None, Some(Found::Off), false);
    }

    /// Starts its time anew when a look finds it switched on again.
    pub(crate) fn wake(&mut self, now: Timestamp) {
        if self.found == Some(Found::Off) {
            (self.since, self.found) = (now, None);
        }
    }

    /// Since when the time it has left runs; none while it is served, or switched off.
    #[must_use]
    pub fn idle(&self) -> Option<Timestamp> {
        if self.found == Some(Found::Off) {
            return None;
        }
        match self.state {
            State::Waiting | State::Taken => Some(self.since),
            State::Quiet => Some(self.wrong.unwrap_or(self.since)),
            State::Live => None,
        }
    }
}

impl Book {
    /// Each name it is about: the one had, and the one wished for beside it.
    pub fn ties(&self) -> impl Iterator<Item = &Tie> {
        self.tie.iter().chain(&self.next)
    }
}
