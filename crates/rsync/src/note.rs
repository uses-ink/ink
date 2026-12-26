use model::Path;

/// What there is to say of what was sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Note {
    /// It is not taken.
    #[error(transparent)]
    Refused(#[from] disk::Refusal),
    /// It is a link.
    #[error("{0} is a link, which ink does not keep")]
    Link(Path),
    /// It is a device or the like.
    #[error("{0} is not a file, so it is not kept")]
    Other(Path),
    /// It never came as the client said it would.
    #[error("{0} changed while it was sent, so it is not kept")]
    Changed(Path),
    /// It is the folder itself that was sent, where what is in it was probably meant.
    #[error("this made a folder {0} on your site: ./{0}/ with a slash after it sends only what is in it")]
    Wrapped(Path),
    /// Some may be missing from the list for no other reason than that.
    #[error("your rsync could not read all of its files, so nothing is deleted")]
    Unread,
}

impl From<disk::Error> for Note {
    fn from(error: disk::Error) -> Self {
        Self::Refused(error.into())
    }
}
