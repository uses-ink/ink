use std::str::FromStr;

use derive_more::Display;
use percent_encoding::{NON_ALPHANUMERIC, percent_encode_byte, utf8_percent_encode};
use unspliced::UrlBuf;
use url::Host;

/// A mail address a reader may write to, as typed with or without `mailto:`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display)]
pub struct Mail(String);

/// A text that is no mail address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a mail address")]
pub struct MailError;

impl FromStr for Mail {
    type Err = MailError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let meant = text.strip_prefix("mailto:");
        let mail = meant.unwrap_or(text);
        // Without `mailto:` a slash says it is a page whose scheme was left out.
        let page = meant.is_none() && mail.contains('/');
        (!page && Self::reaches(mail)).then(|| Self(mail.to_owned())).ok_or(MailError)
    }
}

impl Mail {
    /// Whether a text is one mail address: letters and the signs a name there may have, and a host.
    pub(crate) fn reaches(mail: &str) -> bool {
        let sign = |sign: char| sign.is_ascii_alphanumeric() || ".!#$&'*+-/=^_`{|}~%".contains(sign);
        mail.split_once('@').is_some_and(|(name, host)| {
            !name.is_empty() && name.chars().all(sign) && matches!(Host::parse(host), Ok(Host::Domain(_)))
        })
    }

    /// A link that starts a mail to it about a writing. The address is in percent codes through and through, so that no
    /// page holds it as text for a robot to pick up.
    #[must_use]
    pub fn reply(&self, title: &str) -> Option<UrlBuf> {
        let to: String = self.0.bytes().map(percent_encode_byte).collect();
        let subject = format!("re: {title}");
        let subject = utf8_percent_encode(&subject, NON_ALPHANUMERIC);
        // Never refused: `mailto` is a scheme a page links to.
        UrlBuf::checked(format!("mailto:{to}?subject={subject}")).ok()
    }
}

#[cfg(test)]
mod tests {
    use unspliced::AsUrl as _;

    use super::{Mail, MailError};

    #[test]
    fn one_at_with_a_name_before_it_and_a_host_after_it() {
        for yes in ["wren@example.org", "mailto:wren@example.org", "wren+bikes@bücher.example", "w.r@localhost"] {
            assert!(yes.parse::<Mail>().is_ok(), "{yes}");
        }
        for no in [
            "",
            "@wren",
            "wren@",
            "a@b@c",
            "mailto:",
            "@wren@social.example",
            "wren @example.org",
            "social.example/@wren",
            "mailto:wren@example.org?subject=hi",
            "wren@example.org,robin@example.org",
        ] {
            assert_eq!(no.parse::<Mail>(), Err(MailError), "{no}");
        }
    }

    #[test]
    fn a_reply_spells_the_whole_address_in_codes() {
        let mail: Mail = "wren@example.org".parse().unwrap();
        let link = mail.reply("Salt & why?").unwrap();
        let (_, link) = link.url().parts();
        let to = "%77%72%65%6E%40%65%78%61%6D%70%6C%65%2E%6F%72%67";
        assert_eq!(link, format!("mailto:{to}?subject=re%3A%20Salt%20%26%20why%3F"));
    }
}
