use camino::Utf8PathBuf;
use model::{Blame, Coded, Excerpt, Handle, Near};

/// What someone is told when the cause is nothing they did.
pub const SORRY: &str = "something broke on this side; nothing was changed";

/// What is wrong with the settings or with how a command was given, found before anything is done.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Mistake {
    /// The file of settings could not be read.
    #[error("could not read {path}")]
    #[strum(serialize = "server.unread")]
    Unread {
        /// The file.
        path: Utf8PathBuf,
    },
    /// The file of settings is no TOML.
    #[error("{} does not parse", .at.origin)]
    #[strum(serialize = "server.config")]
    Config {
        /// Where it goes wrong.
        at: Excerpt,
    },
    /// A setting in the file cannot be what it is there.
    #[error("{key} cannot be that")]
    #[strum(serialize = "server.value")]
    Value {
        /// The key of the setting, or of a section.
        key: String,
        /// The value, and why.
        at: Excerpt,
    },
    /// The file has a setting there is not.
    #[error("there is no setting {key}")]
    #[strum(serialize = "server.setting")]
    Setting {
        /// The key as it was typed.
        key: String,
        /// Where, and what was probably meant.
        at: Excerpt,
    },
    /// A variable that is ink's by its name sets nothing.
    #[error("no setting has the variable {name}")]
    #[strum(serialize = "server.variable")]
    Variable {
        /// Its name.
        name: String,
        /// What was probably meant.
        near: Near,
    },
    /// A tar was asked for with a terminal to write it to.
    #[error("a tar is not for a terminal")]
    #[strum(serialize = "server.terminal")]
    Terminal {
        /// Whose it would have been.
        handle: Handle,
    },
    /// A variable sets a setting to what it cannot be.
    #[error("{name} cannot be that: {says}")]
    #[strum(serialize = "server.given")]
    Given {
        /// The variable.
        name: String,
        /// Why not.
        says: String,
    },
}

impl Coded for Mistake {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn excerpt(&self) -> Option<&Excerpt> {
        match self {
            Self::Config { at } | Self::Value { at, .. } | Self::Setting { at, .. } => Some(at),
            Self::Unread { .. } | Self::Terminal { .. } | Self::Variable { .. } | Self::Given { .. } => None,
        }
    }

    fn help(&self) -> String {
        if let Self::Variable { near, .. } = self
            && let Some(meant) = near.question()
        {
            return meant;
        }
        if let Self::Terminal { handle } = self {
            return format!("put it in a file: ink-server writers export {handle} > {handle}.tar");
        }
        let help = match self {
            Self::Unread { .. } => "check its name, and run this as one who may read it, or as root",
            Self::Variable { .. } | Self::Setting { .. } => "ink-server run --help shows every setting",
            Self::Config { .. } | Self::Value { .. } => "set it right there; ink-server run --help shows every setting",
            // Said above, with their name.
            Self::Terminal { .. } => "put it in a file, with >",
            Self::Given { .. } => "set it right, or take it out of the environment",
        };
        help.to_owned()
    }

    /// Each is the host's to put right.
    fn blame(&self) -> Blame {
        Blame::Usage
    }
}
