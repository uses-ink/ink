use std::str::FromStr;

use unspliced::{AsUrl, UrlBuf};
use url::Url;

/// A page on another site, by its whole address: `https://social.example/@wren`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Elsewhere(UrlBuf);

/// A text that is no whole web address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a whole web address")]
pub struct ElsewhereError;

impl FromStr for Elsewhere {
    type Err = ElsewhereError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(text).or(Err(ElsewhereError))?;
        let open = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none();
        if !open {
            return Err(ElsewhereError);
        }
        UrlBuf::checked(String::from(url)).map(Self).or(Err(ElsewhereError))
    }
}

/// The page where readers sign up to get a site's posts by mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signup(pub Elsewhere);

impl FromStr for Signup {
    type Err = ElsewhereError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

impl AsUrl for Signup {
    fn url(&self) -> unspliced::Url<'_> {
        self.0.url()
    }
}

impl Elsewhere {
    /// The address, spelled whole.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl AsUrl for Elsewhere {
    fn url(&self) -> unspliced::Url<'_> {
        self.0.url()
    }
}

#[cfg(test)]
mod tests {
    use super::{Elsewhere, ElsewhereError};

    #[test]
    fn it_is_a_whole_address_on_the_web_that_tells_no_password() {
        assert!("https://social.example/@wren".parse::<Elsewhere>().is_ok());
        assert!("http://example.com".parse::<Elsewhere>().is_ok());
        for no in [
            "",
            "wren",
            "/about/",
            "social.example/@wren",
            "mailto:me@x.test",
            "javascript:alert(1)",
            "https://a:b@x.test",
        ] {
            assert_eq!(no.parse::<Elsewhere>(), Err(ElsewhereError), "{no}");
        }
    }
}
