use std::fmt;

use crate::recipe::{Feed, Recipe};

/// Whose objects these are. Look assets are `public`; a site's pictures may share one space with every other site or
/// not, so callers say which space they mean.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Space {
    /// The one every site shares.
    Public,
    /// One of its own, by name.
    Own(String),
}

/// The address of one object: a BLAKE3 hash of its space, its recipe's kind, and every field of the recipe.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key([u8; 32]);

impl Key {
    /// The key of `recipe` in `space`.
    #[must_use]
    pub fn of<R: Recipe>(space: &Space, recipe: &R) -> Self {
        let mut feed = Feed::new();
        match space {
            Space::Public => feed.number(0),
            Space::Own(name) => feed.number(1).text(name),
        };
        feed.text(R::KIND).number(u64::from(R::FORMAT));
        feed.text(recipe.encoders().locked);
        recipe.feed(&mut feed);
        Self(feed.finish())
    }

    /// The key as 64 lowercase hex digits.
    #[must_use]
    pub fn hex(&self) -> String {
        blake3::Hash::from(self.0).to_string()
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key({})", self.hex())
    }
}
