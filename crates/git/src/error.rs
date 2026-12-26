use gix_hash::ObjectId;
use gix_object::Kind;
use model::{Gate, Size};
use serde::{Deserialize, Serialize};

/// Why a push ended early.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Nothing more came, or nothing more could be sent.
    #[error("the push was cut off")]
    Gone,
    /// The client said something that has no place in the protocol.
    #[error("ink does not understand this git: {0}")]
    Strange(&'static str),
    /// It asks for more changes than ink listens to.
    #[error("that is more branches than ink reads: git push <remote> {}", Gate::BRANCH)]
    Long,
    /// It is not taken.
    #[error("{0}")]
    Refused(Refusal),
    /// The process that reads it died, or took too long.
    #[error("{}", Refusal::Heavy)]
    Crash,
    /// The repository on this side could not be read or written.
    #[error("{}", Refusal::Here)]
    Repo,
}

/// Why something that was pushed is not taken, as git shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "lowercase")]
pub enum Refusal {
    /// It is for another branch.
    #[error("ink keeps {main} only: git push <remote> {name}:{main}", main = Gate::BRANCH)]
    Branch {
        /// The branch.
        name: String,
    },
    /// It is for something that is no branch.
    #[error("ink keeps {} only", Gate::BRANCH)]
    Ref,
    /// Another push was faster.
    #[error("{} moved while you pushed; push again", Gate::BRANCH)]
    Moved,
    /// The pack cannot be read.
    #[error("ink could not read what git packed: push again")]
    Pack,
    /// An object is not what it should be.
    #[error("what was pushed is broken: {id} cannot be read")]
    Broken {
        /// The object.
        id: ObjectId,
    },
    /// It points at a tag, or at something without a history.
    #[error("{} must be a commit, and this is a {found}", Gate::BRANCH)]
    Kind {
        /// What it is.
        found: Kind,
    },
    /// An object neither came nor was here.
    #[error(
        "{id} is not here and was not sent; git push <remote> :{} makes ink forget what it has and keeps your site, then push again",
        Gate::BRANCH
    )]
    Missing {
        /// The object.
        id: ObjectId,
    },
    /// It has more files than fit.
    #[error("that is more than the {limit} files and folders ink takes")]
    Many {
        /// The most.
        limit: usize,
    },
    /// The history has grown too large.
    #[error("all you pushed so far would take more than {}; git push <remote> :{} makes ink forget it and keeps your site, then push again", Size(*limit), Gate::BRANCH)]
    Full {
        /// The most bytes.
        limit: u64,
    },
    /// The disk has no more room for anyone.
    #[error("the server is out of disk space, which is not your doing; push again later")]
    Short,
    /// Reading it took more than there is.
    #[error("the push took too much memory or time to read")]
    Heavy,
    /// It went on for too long.
    #[error("the push took longer than the {seconds} seconds ink waits for one")]
    Slow {
        /// The longest it may take.
        seconds: u64,
    },
    /// Files are missing from the folder that ink would have kept.
    #[error("not all of it could be kept, for the reasons above; push the same again once there is room for it")]
    Part,
    /// The key it came with was removed before the branch was moved.
    #[error("this computer was just removed, so {} stays where it was", Gate::BRANCH)]
    Barred,
    /// The site cannot be built from it.
    #[error("the site could not be built, and is as it was")]
    Unbuilt,
    /// Something is wrong here.
    #[error("something broke on this side")]
    Here,
}

/// What taking a push gives.
pub type Result<T> = exn::Result<T, Error>;

impl Error {
    /// What git is told of it.
    pub(crate) fn refusal(&self) -> Refusal {
        match self {
            Self::Refused(why) => why.clone(),
            Self::Crash => Refusal::Heavy,
            _ => Refusal::Here,
        }
    }
}

impl From<Refusal> for Error {
    fn from(why: Refusal) -> Self {
        Self::Refused(why)
    }
}

/// An error of the process that reads the push, in its words.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct Elsewhere(pub(crate) String);
