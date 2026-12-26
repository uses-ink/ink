use model::Key;

/// What front matter says that ink has something for, whatever a program calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Something ink has a key for.
    Own(Key),
    /// What it is filed under, which is a tag to ink.
    Filed,
    /// What else it is called in links to it.
    Names,
    /// The last part of its address.
    Slug,
    /// Its whole address.
    Address,
}
