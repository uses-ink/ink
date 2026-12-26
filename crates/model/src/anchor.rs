use std::fmt;

use crate::{Path, Route};

/// An element id on a page, the target of `#anchor`: a slug made from heading text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Anchor(String);

impl Anchor {
    /// An anchor from any text: lowercase words joined by dashes, `section` when nothing is left.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let slug = text.parse::<crate::Slug>().map_or_else(|_| "section".to_owned(), |s| s.as_str().to_owned());
        Self(slug)
    }

    /// The same anchor with `-n` added, to keep ids unique on a page.
    #[must_use]
    pub fn numbered(&self, n: usize) -> Self {
        Self(format!("{}-{n}", self.0))
    }

    /// The anchor as text, without `#`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Anchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where a link inside a site goes: a route, an anchor on it, or a file as its neighbour names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Href(String);

impl Href {
    /// An anchor of the page it is written on: `#gears`.
    #[must_use]
    pub fn here(anchor: &Anchor) -> Self {
        Self(format!("#{anchor}"))
    }

    /// The file at `to`, as a writer links to it from the file at `from`: by its name alone when it is beside it.
    #[must_use]
    pub fn between(from: &Path, to: &Path) -> Self {
        if from.parent() == to.parent() {
            Self(Route::encoded(to.name()).to_string())
        } else {
            Self(Route::kept(to).href().to_owned())
        }
    }

    /// It as someone types it in markdown: only what would end a link early stays encoded.
    #[must_use]
    pub fn typed(&self) -> String {
        let plain = percent_encoding::percent_decode_str(&self.0).decode_utf8_lossy();
        let letters = plain.chars().map(|letter| match letter {
            letter if letter.is_ascii() => Route::encoded(letter.encode_utf8(&mut [0; 4])).to_string(),
            letter => letter.to_string(),
        });
        letters.collect()
    }

    /// A route, at an anchor when there is one.
    #[must_use]
    pub fn to(route: &Route, anchor: Option<&Anchor>) -> Self {
        match anchor {
            Some(anchor) => Self(format!("{}#{}", route.href(), anchor.0)),
            None => Self(route.href().to_owned()),
        }
    }
}

impl Href {
    /// A page, opened where it says `text`: a browser that knows [text fragments] goes there, any other to the top.
    ///
    /// [text fragments]: https://wicg.github.io/scroll-to-text-fragment/
    #[must_use]
    pub fn passage(route: &Route, text: &str) -> Self {
        // `-`, `,` and `&` mean something there, so they are encoded too.
        let text = percent_encoding::utf8_percent_encode(text, percent_encoding::NON_ALPHANUMERIC);
        Self(format!("{}#:~:text={text}", route.href()))
    }
}

impl fmt::Display for Href {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl unspliced::AsUrl for Href {
    fn url(&self) -> unspliced::Url<'_> {
        // It starts with `/` or `#`, or has its `:` encoded, so no scheme is read into it.
        unspliced::Url::checked(&self.0).unwrap_or(unspliced::Url::new("/"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Href};
    use crate::Route;

    #[test]
    fn anchors_and_hrefs_pass_unspliced_checks() {
        let anchor = Anchor::from_text("Counting teeth!");
        assert_eq!(anchor.as_str(), "counting-teeth");
        assert!(unspliced::Id::checked(anchor.as_str()).is_ok());
        assert!(unspliced::Id::checked(Anchor::from_text("!!").as_str()).is_ok());
        let href = Href::to(&Route::home(), Some(&anchor));
        assert!(unspliced::Url::checked(&href.0).is_ok());
        assert_eq!(href.0, "/#counting-teeth");
        assert_eq!(Href::here(&anchor).0, "#counting-teeth");
        let between = |from: &str, to: &str| Href::between(&from.parse().unwrap(), &to.parse().unwrap());
        assert_eq!(between("a/b.md", "a/my pic.png").0, "my%20pic.png");
        assert_eq!(between("b.md", "a/index.html").0, "/a/");
        assert_eq!(between("a/b.md", "a/Été à (Zürich).md").typed(), "Été%20à%20%28Zürich%29.md");
        for odd in [between("b.md", "a:b.png"), between("a/b.md", "a/index.html")] {
            assert!(unspliced::Url::checked(&odd.0).is_ok());
        }
    }
}
