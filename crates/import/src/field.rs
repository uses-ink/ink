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

impl Field {
    /// What the themes of several programs call the day of a text, as <https://github.com/satnaing/astro-paper> does. A name that
    /// may be of something else, like `created`, is none.
    pub const PUBLISHED: [&str; 6] =
        ["pubDatetime", "publishedAt", "published_at", "publishedDate", "datePublished", "publishDate"];

    /// The same for the day it was changed.
    pub const CHANGED: [&str; 5] = ["modDatetime", "updatedAt", "updated_at", "updatedDate", "dateModified"];
}
