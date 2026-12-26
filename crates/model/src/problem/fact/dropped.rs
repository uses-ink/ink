use std::fmt;

/// Tags of HTML in one file that are not on its page.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Dropped {
    /// The name of the tag; `None` for words right after a comment or the end of a tag.
    pub tag: Option<String>,
    /// How many more of it the file has.
    pub more: usize,
}

impl fmt::Display for Dropped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.tag {
            Some(tag) => write!(f, "html left out: <{tag}>"),
            None => f.write_str("words left out: they go on where html ends, and are a part of it"),
        }?;
        match self.more {
            0 => Ok(()),
            more => write!(f, ", and {more} more of it in this file"),
        }
    }
}
