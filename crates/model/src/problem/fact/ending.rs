use std::fmt;

/// The end of the name of a file ink does not read, after the dot, when the name has one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Ending(Option<String>);

impl Ending {
    /// Of a name that has this end.
    #[must_use]
    pub fn of(end: &str) -> Self {
        Self(Some(end.to_owned()).filter(|end| !end.is_empty()))
    }
}

impl fmt::Display for Ending {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some(end) => write!(f, "ink does not read .{end}"),
            None => f.write_str("ink has no use for this kind of file"),
        }
    }
}
