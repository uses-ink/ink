use jiff::Timestamp;
use model::Front;
use serde::{Deserialize, Serialize};

use super::Found;

/// What is kept of one writer's domains.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    /// The name they have asked for, if any.
    pub tie: Option<Tie>,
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
    /// When it was asked for.
    pub since: Timestamp,
    /// Since when the looks at it have been wrong, when they are.
    pub wrong: Option<Timestamp>,
    /// What the last look that told something found, when that was not right.
    pub found: Option<Found>,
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
    /// Whether a name is served for them: a file in the folder of names that says so and is not of these is nobody's.
    pub(super) fn serves(&self, name: &Front) -> bool {
        self.tie.as_ref().is_some_and(|tie| tie.state == State::Live && tie.name == *name)
    }
}

impl Tie {
    /// One that was just asked for.
    #[must_use]
    pub fn new(name: Front, now: Timestamp) -> Self {
        Self { name, state: State::Waiting, since: now, wrong: None, found: None }
    }

    /// Since when the time it has left runs; none while it is served.
    #[must_use]
    pub fn idle(&self) -> Option<Timestamp> {
        match self.state {
            State::Waiting => Some(self.since),
            State::Quiet => Some(self.wrong.unwrap_or(self.since)),
            State::Live => None,
        }
    }
}
