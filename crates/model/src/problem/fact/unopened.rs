use std::fmt;

use crate::Near;

/// Why a name under `unlinked` puts nothing on the site.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Unopened {
    /// Nothing of the folder is called so, and what may have been meant.
    Missing(Near),
    /// It stays off the site for the `_` in its path.
    Private,
    /// It is a page, which needs no naming.
    Page,
    /// It is neither a picture nor a file to take home.
    Kind,
}

/// What follows the name in a sentence.
impl fmt::Display for Unopened {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(near) => {
                f.write_str("and not in your folder")?;
                near.question().map_or(Ok(()), |question| write!(f, ". {question}"))
            }
            Self::Private => f.write_str("and stays off your site for the _ in its path"),
            Self::Page => f.write_str("and is a page, which has its address anyway"),
            Self::Kind => f.write_str("and ink puts no such file on a site"),
        }
    }
}
