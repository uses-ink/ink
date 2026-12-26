#[cfg(test)]
mod tests;

use std::fmt;
use std::str::FromStr;

use serde_with::{DeserializeFromStr, SerializeDisplay};
use url::{Host, Url};

use crate::Address;

/// A domain of a writer's own, which shows their site: `blog.example.com`. It is kept as ASCII, in lowercase, with
/// no dot at its end.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, SerializeDisplay, DeserializeFromStr)]
pub struct Front(String);

/// Why a text is no [`Front`], and what to do then.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FrontError {
    /// No domain name at all.
    #[error("that is no domain name. give one like blog.example.com")]
    Shape,
    /// An IP address.
    #[error("that is a number. give a name like blog.example.com")]
    Number,
    /// `example.com`, where the host takes no bare names.
    #[error("{0} cannot point here yet. add www.{0}")]
    Bare(String),
    /// Ink's own, or one under it.
    #[error("{0} is one of ink's own names: give one of yours, like blog.example.com")]
    Ours(String),
    /// Holds ink's domain in it, and reads like ink's.
    #[error("{0} reads like a name of ink's own, so ink does not take it: give another")]
    Alike(String),
}

impl Front {
    /// The most characters of a domain name, and of one of its parts.
    const LONGEST: (usize, usize) = (253, 63);
    /// The most parts of one. Each may be asked about in turn, in the DNS of a stranger.
    const PARTS: usize = 10;

    /// The name a stranger sent, when they sent it just as it is kept. Parsing reads many spellings as one name, so
    /// that alone would say yes to what a certificate is not to be made for.
    #[must_use]
    pub fn sent(text: &str) -> Option<Self> {
        text.parse::<Self>().ok().filter(|front| front.0 == text)
    }

    /// The name as ASCII, as DNS and certificates have it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name as a person reads it: with the letters of a `xn--` name, and that name beside them.
    #[must_use]
    pub fn shown(&self) -> String {
        let (letters, read) = idna::domain_to_unicode(&self.0);
        if read.is_ok() && letters != self.0 { format!("{letters} ({})", self.0) } else { self.0.clone() }
    }

    /// The name someone bought, which this is or is under: `example.co.uk` of `blog.example.co.uk`.
    #[must_use]
    pub fn apex(&self) -> &str {
        psl::domain_str(&self.0).unwrap_or(&self.0)
    }

    /// Whether it is that name itself, at which there can be no CNAME.
    #[must_use]
    pub fn bare(&self) -> bool {
        self.apex() == self.0
    }

    /// The other name a person means by this one: `www.example.com` of `example.com`, and the other way round.
    #[must_use]
    pub fn twin(&self) -> Option<Self> {
        if self.bare() {
            return format!("www.{}", self.0).parse().ok();
        }
        let rest = self.0.strip_prefix("www.")?;
        (rest == self.apex()).then(|| Self(rest.to_owned()))
    }

    /// What of it comes before the name someone bought, as many forms want it: `blog`, or `@` for the name itself.
    #[must_use]
    pub fn label(&self) -> &str {
        self.0.strip_suffix(self.apex()).and_then(|before| before.strip_suffix('.')).unwrap_or("@")
    }

    /// The name one level up, where a record holds for this one too: `example.com` of `blog.example.com`.
    #[must_use]
    pub fn parent(&self) -> &str {
        self.0.split_once('.').map_or("", |(_, parent)| parent)
    }

    /// It and every name above it that has two parts or more, the nearest first.
    pub fn up(&self) -> impl Iterator<Item = &str> {
        std::iter::successors(Some(self.as_str()), |name| name.split_once('.').map(|(_, above)| above))
            .filter(|name| name.contains('.'))
    }

    /// That it is a name ink can show a writer's site at, when ink is at `ink`.
    ///
    /// # Errors
    /// When it is one of ink's own, or reads like one.
    pub fn outside(&self, ink: &Address) -> Result<(), FrontError> {
        let own = ink.name();
        let own: Vec<&str> = own.split('.').collect();
        let parts: Vec<&str> = self.0.split('.').collect();
        match parts.windows(own.len()).position(|window| window == own) {
            Some(at) if at + own.len() == parts.len() => Err(FrontError::Ours(self.0.clone())),
            Some(_) => Err(FrontError::Alike(self.0.clone())),
            None => Ok(()),
        }
    }

    fn part(label: &str) -> bool {
        let letter = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        !label.is_empty()
            && label.len() <= Self::LONGEST.1
            && label.bytes().all(letter)
            && !label.starts_with('-')
            && !label.ends_with('-')
    }
}

impl FromStr for Front {
    type Err = FrontError;

    /// Letters of any script are read, and kept as their `xn--` form. Of a pasted address, the name is taken.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let pasted = Url::parse(text).ok().filter(|url| matches!(url.scheme(), "http" | "https"));
        let text = match &pasted {
            Some(url) if url.port().is_none() && url.username().is_empty() => url.host_str().unwrap_or(text),
            _ => text,
        };
        let text = text.strip_suffix('.').unwrap_or(text);
        // What a URL would read as another thing than a name, or decode.
        if text.contains(['/', ':', '@', '%', '?', '#', '\\']) {
            return Err(FrontError::Shape);
        }
        let name = match Host::parse(text) {
            Ok(Host::Domain(name)) => name,
            Ok(Host::Ipv4(_) | Host::Ipv6(_)) => return Err(FrontError::Number),
            Err(_) => return Err(FrontError::Shape),
        };
        if name.len() > Self::LONGEST.0 || name.split('.').count() > Self::PARTS || !name.split('.').all(Self::part) {
            return Err(FrontError::Shape);
        }
        // One part, or an ending that names are bought under, such as `co.uk`.
        if psl::domain_str(&name).is_none() {
            return Err(FrontError::Shape);
        }
        Ok(Self(name))
    }
}

impl fmt::Display for Front {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Address {
    /// The address of a writer's site at a domain of their own: reached as this one is.
    #[must_use]
    pub fn front(&self, front: &Front) -> Option<Self> {
        let mut url = self.0.clone();
        url.set_host(Some(front.as_str())).ok()?;
        Some(Self(url))
    }
}
