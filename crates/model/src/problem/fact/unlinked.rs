use std::fmt;

use crate::{Key, Media, Path};

/// The line of `_ink.toml` that puts this file on the site though no page links to it: `unlinked = ["cv.pdf"]`.
#[derive(Debug, Clone, Copy)]
pub struct Unlinked<'a>(pub &'a Path);

impl fmt::Display for Unlinked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A JSON string is a TOML one, and no path holds what the two write differently.
        let name = serde_json::to_string(self.0.as_str()).map_err(|_| fmt::Error)?;
        write!(f, "{} = [{name}]", Key::Unlinked)
    }
}

/// Where a file that was on the site still is, now that it is at its address no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Still {
    /// Nowhere: no page links to it.
    Unlinked,
    /// Under the drafts that show it.
    Draft,
}

/// What is said of a file that was on the site at an address and is there no longer.
#[derive(Debug, Clone, Copy)]
pub struct Gone<'a>(pub &'a Path, pub Still);

impl fmt::Display for Gone<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} was on your site until now.", self.0)?;
        if self.1 == Still::Draft {
            return f.write_str(" only a draft shows it now, so its old address leads nowhere.");
        }
        f.write_str(" no page links to it any more.")?;
        // A picture comes back with the page that shows it; any other file may be handed out by its address.
        match self.0.extension().and_then(|end| Media::picture(&end)) {
            Some(_) => Ok(()),
            None => write!(f, " to keep its address: {}", Unlinked(self.0)),
        }
    }
}
