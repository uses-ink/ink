use model::Key;

/// What front matter says that ink has something for, whatever a program calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// Something ink has a key for.
    Own(Key),
    /// The day from which it is to be seen, when that is another than its own.
    Out,
    /// What it is filed under, which is a tag to ink.
    Filed,
    /// What else it is called in links to it.
    Names,
    /// The last part of its address.
    Slug,
    /// Its whole address.
    Address,
}
