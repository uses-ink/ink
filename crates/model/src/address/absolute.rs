use std::fmt;

use url::Url;

/// An absolute URL on a site: an [`Address`] and a route, for feeds, sitemaps and canonical links.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Absolute(pub(super) Url);

impl Absolute {
    /// The part of that page called `id`.
    #[must_use]
    pub fn part(mut self, id: &str) -> Self {
        self.0.set_fragment(Some(id));
        self
    }

    /// The URL as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl unspliced::AsUrl for Absolute {
    fn url(&self) -> unspliced::Url<'_> {
        // An address is http or https by construction, so the check cannot refuse it.
        unspliced::Url::checked(self.as_str()).unwrap_or(unspliced::Url::new("/"))
    }
}

impl fmt::Display for Absolute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
