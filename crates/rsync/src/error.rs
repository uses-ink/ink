use model::{Path, PathError, Visible};

/// Why an upload over rsync ended early.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Nothing more came, or nothing more could be sent.
    #[error("what came last was cut off, so it is not kept")]
    Gone,
    /// The client said it gave up.
    #[error("your rsync gave up")]
    Stopped,
    /// It speaks a protocol ink does not.
    #[error("your rsync speaks protocol {theirs}, and ink needs {least} or later")]
    Old {
        /// The one it speaks.
        theirs: i32,
        /// The oldest ink does.
        least: i32,
    },
    /// It said something that has no place in the protocol.
    #[error("ink does not understand this rsync: {0}")]
    Strange(&'static str),
    /// It said more, beside its files, than ink listens to.
    #[error("your rsync sent too long a list of files or rules: send fewer files at once, or give it fewer rules")]
    Long,
    /// It wants files instead of bringing them.
    #[error("ink takes files over rsync and sends none: scp -r fetches all that is here")]
    Sends,
    /// It was run here by hand.
    #[error("run rsync on your own computer, with this host and a colon before the folder it goes to")]
    Local,
    /// It names more than one place to put files.
    #[error("send to one place at a time")]
    Places,
    /// It has an option ink cannot honour.
    #[error("ink does not know the {option} of rsync")]
    Option {
        /// The option, as typed.
        option: String,
    },
    /// Its options make no sense.
    #[error("ink does not know this rsync")]
    Options,
    /// It leaves files out by a rule ink cannot follow, so ink cannot know what to spare.
    #[error(
        "ink cannot follow the rule \"{}\", so it does not know what --delete may delete: drop that rule, or drop --delete",
        Visible::line(rule)
    )]
    Rule {
        /// The rule, as sent.
        rule: String,
    },
    /// It offers no way to sum up or compress files that ink knows.
    #[error("ink knows none of what your rsync offers: {}", Visible::line(offers))]
    Offers {
        /// The names of those it has.
        offers: String,
    },
    /// It has more files than fit.
    #[error("that is more than the {limit} files and folders there is room for")]
    Many {
        /// The most.
        limit: usize,
    },
    /// It names a place that can be none.
    #[error("{0}")]
    Place(PathError),
    /// It wants files in what is a file.
    #[error("{path} is a file, so nothing can go in it")]
    File {
        /// The file.
        path: Path,
    },
}

/// What reading and writing the protocol gives.
pub type Result<T> = exn::Result<T, Error>;

impl Error {
    /// The code a client is told to end with, which it puts in words of its own.
    #[must_use]
    pub fn code(&self) -> u32 {
        match self {
            Self::Old { .. } | Self::Strange(_) | Self::Long => 2,
            _ => 4,
        }
    }
}
