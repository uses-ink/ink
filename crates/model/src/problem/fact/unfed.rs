use std::fmt;

/// Why a site has no feed for a newsletter service to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unfed {
    /// Its writer turned it off.
    Off,
    /// It has no post yet.
    Early,
}

impl fmt::Display for Unfed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Off => "this site has no feed, so a service that reads it has nothing to mail",
            Self::Early => "your first post makes the feed. until then nobody is shown \"posts by mail\"",
        })
    }
}
