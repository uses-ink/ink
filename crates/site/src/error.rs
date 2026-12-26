use model::{Blame, Coded, Excerpt, Problem, Size, Special};

/// A build that could not happen at all. A problem with one file is a diagnostic in the report instead.
///
/// Each variant names its stable code, documented in `docs/reference/codes.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, strum::IntoStaticStr, strum::VariantNames)]
#[non_exhaustive]
pub enum Error {
    /// More files than the host allows.
    #[error("the folder holds more than {limit} files")]
    #[strum(serialize = "site.limit.files")]
    TooMany {
        /// The host's limit.
        limit: usize,
    },
    /// More bytes than the host allows.
    #[error("the folder holds more than {limit}")]
    #[strum(serialize = "site.limit.bytes")]
    TooBig {
        /// The host's limit.
        limit: Size,
    },
    /// The root `_ink.toml` does not parse, so no settings can be trusted.
    #[error("{} does not parse", Special::Settings)]
    #[strum(serialize = "site.settings")]
    Settings {
        /// Where, and what the parser says.
        at: Excerpt,
    },
    /// The root `_ink.toml` is there and was not read, so nothing is known of what it asks for.
    #[error("{file} was not read: {0}", file = Special::Settings)]
    #[strum(serialize = "site.settings.unread")]
    SettingsUnread(Problem),
    /// The root `_ink.toml` is larger than the host reads.
    #[error("{} holds more than {limit}", Special::Settings)]
    #[strum(serialize = "site.limit.settings")]
    Wordy {
        /// The host's limit.
        limit: Size,
    },
    /// The finished site is larger than the host allows.
    #[error("the finished site is larger than {limit}")]
    #[strum(serialize = "site.limit.output")]
    Output {
        /// The host's limit.
        limit: Size,
    },
    /// An emitter could not write a file; the cause names which.
    #[error("a file of the site could not be written")]
    #[strum(serialize = "site.emit")]
    Emit,
}

impl Coded for Error {
    fn code(&self) -> &'static str {
        self.into()
    }

    fn help(&self) -> String {
        match self {
            Self::TooMany { .. } => "leave some out".to_owned(),
            Self::TooBig { .. } => "leave some out, pictures first".to_owned(),
            Self::Settings { .. } => "fix it there".to_owned(),
            Self::SettingsUnread(_) => "send it as a file of text in UTF-8".to_owned(),
            Self::Wordy { .. } => "leave out what ink does not use".to_owned(),
            Self::Output { .. } => {
                "leave some pictures out or send them smaller, or shorten the menu or footer, which is on every page; a file \
                 that several drafts show counts once for each"
                    .to_owned()
            }
            Self::Emit => "this is a bug in ink; nothing was replaced".to_owned(),
        }
    }

    fn blame(&self) -> Blame {
        match self {
            Self::Emit => Blame::Ink,
            _ => Blame::Folder,
        }
    }

    fn bars(&self) -> Option<model::Code> {
        match self {
            Self::Settings { .. } => Some(model::Code::SettingsSyntax),
            Self::SettingsUnread(problem) => Some(problem.into()),
            Self::Wordy { .. } => Some(model::Code::FileBig),
            _ => None,
        }
    }

    fn excerpt(&self) -> Option<&Excerpt> {
        match self {
            Self::Settings { at } => Some(at),
            _ => None,
        }
    }
}
