use std::borrow::Cow;
use std::str::FromStr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::ascii::digit1;
use winnow::combinator::{alt, eof, opt, peek, preceded, terminated};
use winnow::token::{one_of, take_while};
use winnow::{Parser as _, Result};

/// Where someone was who opened a page, as far as their browser says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source<H = Host> {
    /// On the site itself.
    Own,
    /// It is not said: they typed the address, or came from a mail, an app or a page that tells nobody.
    Unsaid,
    /// At this host.
    Host(H),
}

impl<H> Source<H> {
    /// The same with the host as something else.
    pub fn map<T>(self, to: impl FnOnce(H) -> T) -> Source<T> {
        match self {
            Self::Own => Source::Own,
            Self::Unsaid => Source::Unsaid,
            Self::Host(host) => Source::Host(to(host)),
        }
    }

    pub fn as_ref(&self) -> Source<&H> {
        match self {
            Self::Own => Source::Own,
            Self::Unsaid => Source::Unsaid,
            Self::Host(host) => Source::Host(host),
        }
    }
}

/// The name of a site that led here, in small letters and without `www.`.
///
/// It is a name in the public DNS: a number, or a name that only means something at someone's home, tells who came and not
/// from where. Shared, because what it leads to is counted by it as well.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, SerializeDisplay, DeserializeFromStr, derive_more::Display)]
pub struct Host(Arc<str>);

/// The same as a request says it, which is only copied when no such host was counted before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named<'r>(Cow<'r, str>);

/// The text is no such name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("that is no host in the public DNS")]
pub struct HostError;

impl Host {
    /// The most bytes of a name in the DNS. A browser sends what it is told to, and all that is counted is written down.
    const MOST: usize = 253;
    /// Endings of names that are no one's on the internet (RFC 6761, 6762, 7686, 8375).
    const SPECIAL: [&str; 6] = ["localhost", "local", "internal", "arpa", "invalid", "onion"];

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether it is a name in the public DNS.
    fn public(name: &str) -> bool {
        let part = |part: &str| {
            !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        };
        let last = name.split('.').next_back().filter(|last| last.bytes().any(|byte| byte.is_ascii_alphabetic()));
        let public = name.contains('.') && last.is_some_and(|last| !Self::SPECIAL.contains(&last));
        name.len() <= Self::MOST && public && name.split('.').all(part)
    }
}

impl FromStr for Host {
    type Err = HostError;

    fn from_str(text: &str) -> std::result::Result<Self, HostError> {
        // As it was written down: what a request says is made even in `Named`, and only there.
        let even = !text.bytes().any(|byte| byte.is_ascii_uppercase());
        (even && Self::public(text)).then(|| Self(text.into())).ok_or(HostError)
    }
}

impl From<&Named<'_>> for Host {
    fn from(named: &Named<'_>) -> Self {
        Self(named.as_str().into())
    }
}

impl std::borrow::Borrow<str> for Host {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl<'r> Named<'r> {
    /// The host in a web address: of `https://news.test/a?b` it is `news.test`.
    pub fn linked(address: &'r str) -> Option<&'r str> {
        let scheme = ("http", opt('s'), "://");
        preceded(scheme, Self::host).parse_next(&mut &*address).ok()
    }

    /// The host before a port, if there is one.
    pub fn asked(host: &'r str) -> Option<&'r str> {
        Self::host.parse_next(&mut &*host).ok()
    }

    fn host(from: &mut &'r str) -> Result<&'r str> {
        let name = take_while(1.., |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        let end = (opt((':', digit1)), alt((one_of(['/', '?', '#']).void(), eof.void())));
        terminated(name, peek(end)).parse_next(from)
    }

    /// The name of a host, if it is one in the public DNS.
    pub fn read(host: &'r str) -> Option<Self> {
        let bare = |host: &&'r str| {
            let (first, rest) = host.split_once('.')?;
            (first.eq_ignore_ascii_case("www") && rest.contains('.')).then_some(rest)
        };
        let host = std::iter::successors(Some(host.trim_end_matches('.')), bare).last()?;
        let large = host.bytes().any(|byte| byte.is_ascii_uppercase());
        let name = if large { Cow::Owned(host.to_ascii_lowercase()) } else { Cow::Borrowed(host) };
        Host::public(&name).then_some(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Named;

    #[test]
    fn a_host_is_a_public_name_and_never_a_number_or_a_home() {
        let read = |text: &str| Named::read(text).map(|named| named.as_str().to_owned());
        assert_eq!(read("WWW.News.test."), Some("news.test".to_owned()));
        assert_eq!(read("www.WWW.news.test"), Some("news.test".to_owned()));
        assert_eq!((read("www.www.com"), read("www.com")), (Some("www.com".to_owned()), Some("www.com".to_owned())));
        assert_eq!(read("com.google.android.gm"), Some("com.google.android.gm".to_owned()));
        let long = format!("{}.test", "a".repeat(253));
        for no in ["", ".", "192.168.1.5", "10.1", "[::1]", "nas", "me.local", "a..b", "=1+1.test", &long] {
            assert_eq!(read(no), None, "{no}");
        }
    }

    #[test]
    fn the_host_of_an_address_is_read_and_nothing_else_of_it() {
        for (address, host) in [
            ("https://news.test", Some("news.test")),
            ("http://news.test:8080/~jane?mail=jane#x", Some("news.test")),
            ("android-app://com.reddit.frontpage/", None),
            ("https://jane@news.test/", None),
            ("https://[::1]/", None),
            ("https://news.test:x/", None),
            ("news.test", None),
        ] {
            assert_eq!(Named::linked(address), host, "{address}");
        }
        assert_eq!(Named::asked("wren.uses.ink:443"), Some("wren.uses.ink"));
    }
}
