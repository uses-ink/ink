use crate::{Path, Route};

/// What has an address on the site.
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, derive_more::From)]
pub enum Holder {
    /// A file ink writes itself.
    Ink(Route),
    /// A file or folder of the writer.
    File(Path),
    /// The page of a tag.
    #[display("tag {_0}")]
    Tag(String),
}
