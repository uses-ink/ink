use url::Url;

use super::words::Words;
use crate::body::Turn;

/// Something a page plays or holds in a window, by its address. ink leads to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Film(String);

impl Film {
    /// The one at `src`.
    pub fn new(src: &str) -> Self {
        Self(src.trim().to_owned())
    }

    /// The address, if it is on another host than the page.
    fn far(&self) -> Option<Url> {
        let here = Url::parse("https://localhost/").ok()?;
        here.join(&self.0).ok().filter(|url| url.host() != here.host())
    }

    /// A link to it, as markdown.
    pub fn link(&self) -> Turn {
        if let Some(url) = self.far() {
            return Turn::web(url.as_str(), "");
        }
        let name = self.0.split(['?', '#']).next().and_then(|path| path.split('/').next_back());
        Turn::link(&Words(name.unwrap_or(&self.0)).to_string(), &self.0)
    }
}
