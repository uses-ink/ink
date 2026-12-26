use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Handle, Path, Route};

/// What the addresses of a writer's drafts are made from: whoever has it can tell them all. A server has one, and makes
/// each writer's [from it](Self::of).
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret([u8; 32]);

impl Secret {
    /// One made of these bytes, which must be random where strangers can ask for pages.
    #[must_use]
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// A writer's own, from the one of their server. It says nothing of that one, nor of another writer's.
    #[must_use]
    pub fn of(&self, handle: &Handle) -> Self {
        Self(*blake3::keyed_hash(&self.0, handle.as_str().as_bytes()).as_bytes())
    }

    /// The address of the draft at this path: it stays while the draft is changed, and nobody can guess it.
    #[must_use]
    pub fn route(&self, path: &Path) -> Route {
        Route::draft(blake3::keyed_hash(&self.0, path.as_str().as_bytes()).as_bytes())
    }
}

/// Says nothing of it: errors and logs may show it.
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Secret").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::Secret;

    #[test]
    fn a_draft_keeps_its_address_and_shares_it_with_no_other() {
        let [one, two] = [1, 2].map(|byte| Secret::new([byte; 32]));
        let [plan, other] = ["plan.md", "other.md"].map(|name| name.parse().unwrap());
        assert_eq!(one.route(&plan), one.route(&plan));
        assert_ne!(one.route(&plan), one.route(&other));
        assert_ne!(one.route(&plan), two.route(&plan));
        assert!(one.route(&plan).as_str().starts_with("/drafts/"));
        assert_eq!(format!("{one:?}"), "Secret { .. }");
    }

    #[test]
    fn each_writer_has_one_of_their_own_which_stays() {
        let server = Secret::new([7; 32]);
        let [wren, robin] = ["wren", "robin"].map(|name| server.of(&name.parse().unwrap()));
        assert!(wren == server.of(&"wren".parse().unwrap()) && wren != robin && wren != server);
        let plan = "plan.md".parse().unwrap();
        assert_ne!(wren.route(&plan), robin.route(&plan));
        // One whose name is as another's file has none of its address.
        assert_ne!(server.route(&"wren".parse().unwrap()), wren.route(&"wren".parse().unwrap()));
    }
}
