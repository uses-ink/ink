use show::{Tone, Words};

/// How bad it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Unknown,
    Odd,
    Wrong,
}

impl Verdict {
    pub fn word(self) -> Words {
        match self {
            Self::Fine => Tone::Good.say("ok"),
            Self::Unknown => Tone::Quiet.say("?"),
            Self::Odd => Tone::Odd.say("warn"),
            Self::Wrong => Tone::Bad.say("wrong"),
        }
    }
}
