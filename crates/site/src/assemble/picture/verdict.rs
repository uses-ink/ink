use model::{Hash, Problem, Reason};
use serde::{Deserialize, Serialize};
use store::{Shelf, Store, Unread};

use super::Shrinking;
use super::photo::Photo;

/// Why a picture whose header promised that it can be read cannot, as it is kept for the next build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Verdict {
    /// What the decoder said.
    Broken(String),
    /// It took more memory than it may.
    Heavy,
}

impl Shrinking<'_> {
    /// Keeps why a picture cannot be read, so that no other build tries.
    pub(super) fn refuse<S: Store>(&self, source: Hash, problem: Problem, kept: &Shelf<S>) -> Problem {
        let verdict = match &problem {
            Problem::PictureBroken { reason } => Some(Verdict::Broken(reason.to_string())),
            Problem::PictureHeavy { .. } => Some(Verdict::Heavy),
            _ => None,
        };
        // One that is not kept is only tried again.
        if let Some(bytes) = verdict.and_then(|verdict| serde_json::to_vec(&verdict).ok()) {
            kept.keep(&self.unread(source), bytes);
        }
        problem
    }

    /// Why an earlier build could not read this picture, if one tried.
    pub(super) fn verdict<S: Store>(&self, source: Hash, kept: &Shelf<S>) -> Option<Problem> {
        let verdict = serde_json::from_slice(&kept.find(&self.unread(source))?).ok()?;
        Some(match verdict {
            Verdict::Broken(why) => Problem::PictureBroken { reason: Reason::of(why) },
            Verdict::Heavy => Photo::heavy(self.shrink.memory),
        })
    }

    fn unread(&self, source: Hash) -> Unread {
        Unread { source, memory: self.shrink.memory }
    }
}
