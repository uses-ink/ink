use crate::List;

/// The index of a [`Tag`] in [`Site::tags`](crate::Site::tags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TagId(pub usize);

/// A word writers put on what belongs together.
#[derive(Debug, Clone)]
pub struct Tag {
    /// The word, spelled as it is most.
    pub name: String,
    /// The writings that have it; `None` when it has no page, since something else has its address.
    pub list: Option<List>,
}
