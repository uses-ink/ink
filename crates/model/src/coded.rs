use crate::Excerpt;

/// An error with a stable code, documented in `docs/reference/codes.md`, and what to do about it.
pub trait Coded: std::error::Error {
    /// The code: `disk.read`, `site.limit.files`.
    fn code(&self) -> &'static str;

    /// What to do about it.
    fn help(&self) -> String;

    /// Whose move it is.
    fn blame(&self) -> Blame;

    /// What is wrong with the settings of the whole site, where that is what keeps it from being built.
    fn bars(&self) -> Option<crate::Code> {
        None
    }

    /// The text it is about, when it is about one.
    fn excerpt(&self) -> Option<&Excerpt> {
        None
    }
}

/// Whose move it is after a failure, which is what the exit code of a command says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::VariantArray)]
pub enum Blame {
    /// The writer's: something in the folder.
    Folder,
    /// That of whoever ran the command: what they asked for cannot be done.
    Usage,
    /// The machine's: a disk, a permission, a port.
    Machine,
    /// Ink's own: a bug.
    Ink,
}

impl Blame {
    /// The exit code that says it.
    #[must_use]
    pub const fn exit(self) -> u8 {
        match self {
            Self::Folder => 1,
            Self::Usage => 2,
            Self::Machine => 3,
            Self::Ink => 4,
        }
    }

    /// What an exit code other than 0 says, if a command of ink gave it.
    #[must_use]
    pub fn read(code: i32) -> Option<Self> {
        let all = <Self as strum::VariantArray>::VARIANTS;
        all.iter().copied().find(|blame| i32::from(blame.exit()) == code)
    }
}
