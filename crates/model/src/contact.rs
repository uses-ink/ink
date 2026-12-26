use std::str::FromStr;

use derive_more::Display;
use unspliced::{AsUrl, UrlBuf};
use url::{Host, Url};

/// Where a stranger writes to whoever runs a server: a mail address or a page, as `mailto:` or `https://`.
#[derive(Debug, Clone, PartialEq, Eq, Display)]
#[display("{read}")]
pub struct Contact {
    read: Url,
    /// The same, as a page may link to it.
    link: UrlBuf,
}

/// Why a text is no [`Contact`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ContactError {
    /// Not a URL at all.
    #[error("it is no address: a mail address is written mailto:you@example.org")]
    Url,
    /// Neither a mail address nor a page.
    #[error("it starts with neither mailto: nor https://")]
    Scheme,
    /// A `mailto:` that names nobody.
    #[error("there is no mail address after mailto:")]
    Nobody,
}

impl FromStr for Contact {
    type Err = ContactError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(text).map_err(|_| ContactError::Url)?;
        match url.scheme() {
            "https" => {}
            "mailto" if Self::reaches(url.path()) => {}
            "mailto" => return Err(ContactError::Nobody),
            _ => return Err(ContactError::Scheme),
        }
        let link = UrlBuf::checked(url.to_string()).or(Err(ContactError::Url))?;
        Ok(Self { read: url, link })
    }
}

impl Contact {
    /// Whether a text is one mail address: letters and the signs a name there may have, and a host.
    fn reaches(mail: &str) -> bool {
        let sign = |sign: char| sign.is_ascii_alphanumeric() || ".!#$&'*+-/=^_`{|}~%".contains(sign);
        mail.split_once('@').is_some_and(|(name, host)| {
            !name.is_empty() && name.chars().all(sign) && matches!(Host::parse(host), Ok(Host::Domain(_)))
        })
    }

    /// The whole of it, as a link leads there.
    #[must_use]
    pub fn link(&self) -> &str {
        self.read.as_str()
    }

    /// As a person reads or copies it: a mail address without `mailto:`, a page without its scheme, and neither with what
    /// is asked of it.
    #[must_use]
    pub fn written(&self) -> &str {
        let past = if self.read.scheme() == "mailto" { url::Position::BeforePath } else { url::Position::BeforeHost };
        self.read[past..url::Position::AfterPath].trim_end_matches('/')
    }
}

impl AsUrl for Contact {
    fn url(&self) -> unspliced::Url<'_> {
        self.link.url()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contact_is_a_mail_address_or_a_page() {
        let read = |text: &str| text.parse::<Contact>().map(|contact| contact.written().to_owned());
        assert_eq!(read("mailto:hi@example.org").as_deref(), Ok("hi@example.org"));
        assert_eq!(read("https://example.org/ask/").as_deref(), Ok("example.org/ask"));
        assert_eq!(read("hi@example.org"), Err(ContactError::Url));
        assert_eq!(read("mailto:hi+ink@example.org?subject=hello there").as_deref(), Ok("hi+ink@example.org"));
        for nobody in ["mailto:", "mailto:@", "mailto:hi@", "mailto:@example.org", "mailto:a b@example.org"] {
            assert_eq!(read(nobody), Err(ContactError::Nobody), "{nobody}");
        }
        for odd in ["mailto:<b>@example.org", "mailto:a@example.org,b@example.org", "mailto:a](z)@example.org"] {
            assert_eq!(read(odd), Err(ContactError::Nobody), "{odd}");
        }
        assert_eq!(read("http://example.org/ask"), Err(ContactError::Scheme));
        assert_eq!(read("javascript:alert(1)"), Err(ContactError::Scheme));
    }
}
