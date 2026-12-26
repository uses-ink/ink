use model::Change;

use crate::{Tone, Words};

impl Words {
    /// The mark of a file that is not as it was.
    #[must_use]
    pub fn mark(change: Change) -> Self {
        match change {
            Change::New => Tone::Good.say("+"),
            Change::Changed => Tone::Odd.say("~"),
            Change::Removed => Tone::Bad.say("-"),
            Change::Same => " ".into(),
        }
    }
}
