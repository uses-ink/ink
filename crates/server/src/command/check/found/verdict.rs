use ink_server::Outlook;
use show::{Tone, Words};

use super::Found;

#[cfg(test)]
mod tests;

/// How bad it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    #[serde(rename = "ok")]
    Fine,
    Unknown,
    /// Worth saying, and nothing the host has to act on: it fails nothing.
    Hint,
    #[serde(rename = "warn")]
    Odd,
    Wrong,
}

impl Verdict {
    /// Whether `check` ends with 1 for it; `strict` counts a warning.
    pub fn fails(self, strict: bool) -> bool {
        self == Self::Wrong || (strict && self == Self::Odd)
    }

    pub fn word(self) -> Words {
        match self {
            Self::Fine => Tone::Good.say("ok"),
            Self::Unknown => Tone::Quiet.say("?"),
            Self::Hint => Tone::Quiet.say("hint"),
            Self::Odd => Tone::Odd.say("warn"),
            Self::Wrong => Tone::Bad.say("wrong"),
        }
    }
}

impl Found {
    pub fn verdict(&self) -> Verdict {
        match self {
            Self::Settings { .. }
            | Self::Free { .. }
            | Self::Ours { .. }
            | Self::Unmade { .. }
            | Self::Folder { .. }
            | Self::Layout(Outlook::Same { .. })
            | Self::Walls
            | Self::Room(_)
            | Self::Volume(_)
            | Self::Clock
            | Self::Backup { .. }
            | Self::Local { .. }
            | Self::Local443
            | Self::Names { .. }
            | Self::Secure { .. }
            | Self::Valid { .. } => Verdict::Fine,
            Self::Low { .. } | Self::NoClock | Self::Offline => Verdict::Unknown,
            // Said, and nothing to act on: the host chose it, or its settings allow what this machine cannot do.
            Self::Unconfined
            | Self::Unheld { .. }
            | Self::Tight(_)
            | Self::Beside { .. }
            | Self::Never { .. }
            | Self::Numbered { .. }
            | Self::Loop { .. }
            | Self::Insecure { inside: true } => Verdict::Hint,
            // What the host is to act on.
            Self::Open { .. }
            | Self::Layout(Outlook::Forward { .. })
            | Self::Nameless { .. }
            | Self::Promised { .. }
            | Self::Filled(_)
            | Self::Drifting
            | Self::Stale { .. }
            | Self::Apart { .. }
            | Self::Insecure { inside: false }
            | Self::Unrenewed { .. } => Verdict::Odd,
            Self::Busy { .. }
            | Self::Unbound { .. }
            | Self::Foreign { .. }
            | Self::Unwritable { .. }
            | Self::Layout(Outlook::Newer { .. })
            | Self::Stray { .. }
            | Self::Illegible { .. }
            | Self::Unpeopled { .. }
            | Self::Unread { .. }
            | Self::NoBuild { .. }
            | Self::Short(_)
            | Self::Unnamable { .. }
            | Self::Refused { .. } => Verdict::Wrong,
        }
    }
}
