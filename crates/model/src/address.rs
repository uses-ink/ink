mod absolute;
mod reach;

use std::fmt;
use std::str::FromStr;

use percent_encoding::percent_decode_str;
use url::{Host, Url};

use crate::{Anchor, Path, Place, Route};
pub use absolute::Absolute;

/// Where a site lives: a scheme and a host, no path: `https://wren.uses.ink`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Address(pub(crate) Url);

/// Why a text is not an [`Address`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    /// Not a URL at all.
    #[error("it is no web address, which starts with https://")]
    Url,
    /// Not `http://` or `https://`.
    #[error("it starts with neither http:// nor https://")]
    Scheme,
    /// Has a path, a query or a user.
    #[error("it has more than a scheme and a host, and a site lives at the top of one, not in a folder of it")]
    Shape,
}

/// What a link written in a file of the site leads to, read as a browser would read it there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reference {
    /// Another site, or something that is no page (`mailto:`).
    Web,
    /// Another site over plain `http://`, which a page over https links to and shows no picture of.
    Plain,
    /// An anchor of the document it is written in.
    Here(Anchor),
    /// Something of this site, by its file or its address.
    Local(Local),
}

/// A link to something of this site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    /// Where it leads in the folder; `None` when no file could have that name.
    pub place: Option<Place>,
    /// Whether it is written as a page: with a final `/`, or with no extension.
    pub page: bool,
    /// The anchor after `#`.
    pub anchor: Option<Anchor>,
}

impl FromStr for Address {
    type Err = AddressError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let url = Url::parse(text).map_err(|_| AddressError::Url)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(AddressError::Scheme);
        }
        let bare = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
        if bare && url.username().is_empty() && url.password().is_none() {
            Ok(Self(url))
        } else {
            Err(AddressError::Shape)
        }
    }
}

impl Address {
    /// The host alone, as one types it: `uses.ink`.
    #[must_use]
    pub fn name(&self) -> String {
        self.0.host().map(|host| host.to_string()).unwrap_or_default()
    }

    /// The address of any page as one says it aloud: the host, the path and what is asked of it, which may be all that
    /// tells two apart. One without a host is what follows its scheme, as in `mailto:`.
    #[must_use]
    pub fn spoken(written: &str) -> String {
        let Ok(url) = Url::parse(written) else { return written.to_owned() };
        let read = |part: &str| {
            let read = percent_decode_str(part).decode_utf8_lossy();
            // What nobody can say stays as it is written.
            if read.contains(char::is_control) { part.to_owned() } else { read.into_owned() }
        };
        let path = read(url.path());
        let host = match url.host() {
            Some(Host::Domain(name)) => match idna::domain_to_unicode(name) {
                (letters, Ok(())) => letters,
                (_, Err(_)) => name.to_owned(),
            },
            Some(host) => host.to_string(),
            None => return path,
        };
        let asked = url.query().map(|query| format!("?{}", read(query))).unwrap_or_default();
        format!("{host}{}{asked}", path.trim_end_matches('/'))
    }

    /// The host it is at.
    pub(crate) fn host_part(&self) -> url::Host {
        self.0.host().map_or_else(|| url::Host::Domain(String::new()), |host| host.to_owned())
    }

    /// Whether this is the host a browser asks for.
    #[must_use]
    pub fn at_host(&self, host: &str) -> bool {
        Self::host(host).is_some_and(|host| self.0.host().map(|own| own.to_owned()) == Some(host))
    }

    /// A host as a browser may send it: with the dot that ends a whole name, or without.
    fn host(text: &str) -> Option<Host> {
        Host::parse(text.strip_suffix('.').unwrap_or(text)).ok()
    }

    /// The absolute URL of a route on this site.
    #[must_use]
    pub fn at(&self, route: &Route) -> Absolute {
        let mut url = self.0.clone();
        url.set_path(route.href());
        Absolute(url)
    }

    /// What a link to another site leads to from anywhere: one that names no scheme takes this site's.
    #[must_use]
    pub fn whole(&self, written: &str) -> Option<Absolute> {
        self.0.join(written).ok().map(Absolute)
    }

    /// Reads a link `written` in the file at `from`.
    ///
    /// # Errors
    /// When a browser would make no URL of it.
    pub fn read(&self, from: &Path, written: &str) -> Result<Reference, url::ParseError> {
        match Url::parse(written) {
            Err(url::ParseError::RelativeUrlWithoutBase) => {}
            Ok(url) => return Ok(if url.scheme() == "http" { Reference::Plain } else { Reference::Web }),
            Err(error) => return Err(error),
        }
        let here = self.at(&Route::kept(from)).0;
        let url = here.join(written)?;
        if url.origin() != here.origin() {
            return Ok(Reference::Web);
        }
        let fragment = url.fragment().filter(|fragment| !fragment.is_empty());
        let anchor = fragment.map(|fragment| Anchor::from_text(&percent_decode_str(fragment).decode_utf8_lossy()));
        Ok(match anchor {
            Some(anchor) if url.path() == here.path() && url.query().is_none() => Reference::Here(anchor),
            anchor => Reference::Local(Local::of(&url, anchor)),
        })
    }

    /// A whole address as written, read: `//host/x` takes the scheme of the page it is on.
    #[must_use]
    pub fn parsed(&self, written: &str) -> Option<Url> {
        if written.starts_with("//") { self.0.join(written) } else { Url::parse(written) }.ok()
    }

    /// What a whole address names on this site: `None` when it is one of another.
    #[must_use]
    pub fn within(&self, url: &Url) -> Option<Local> {
        (url.host() == self.0.host()).then(|| Self::here(url))
    }

    /// The same, also of one at the name beside this, with `www.` or without: a server may send from there to here.
    #[must_use]
    pub fn beside(&self, url: &Url) -> Option<Local> {
        fn bare(url: &Url) -> Option<&str> {
            url.host_str().map(|host| host.strip_prefix("www.").unwrap_or(host))
        }
        (bare(url) == bare(&self.0)).then(|| Self::here(url))
    }

    fn here(url: &Url) -> Local {
        let fragment = url.fragment().filter(|fragment| !fragment.is_empty());
        let anchor = fragment.map(|fragment| Anchor::from_text(&percent_decode_str(fragment).decode_utf8_lossy()));
        Local::of(url, anchor)
    }

    /// [`Self::within`] what [`Self::parsed`] reads.
    #[must_use]
    pub fn inside(&self, written: &str) -> Option<Local> {
        self.within(&self.parsed(written)?)
    }

    /// What a link `written` in the file at `from` leads to among these addresses of one site, whether it is written as a
    /// file or as a whole address; `None` when it leads elsewhere, or nowhere but down the page.
    #[must_use]
    pub fn leads(addresses: [&Self; 2], from: &Path, written: &str) -> Option<Local> {
        let [address, given] = addresses;
        match address.read(from, written) {
            Ok(Reference::Local(to)) => Some(to),
            Ok(Reference::Web | Reference::Plain) => {
                let url = address.parsed(written)?;
                address.beside(&url).or_else(|| given.beside(&url))
            }
            Ok(Reference::Here(_)) | Err(_) => None,
        }
    }

    /// The route a writer types as an address of this site (an alias): `None` unless it starts with `/` and is
    /// a path alone.
    #[must_use]
    pub fn route(&self, written: &str) -> Option<Route> {
        let url = self.0.join(written).ok().filter(|url| url.origin() == self.0.origin())?;
        let bare = written.starts_with('/') && url.query().is_none() && url.fragment().is_none();
        bare.then(|| Local::of(&url, None).route())?
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.origin().ascii_serialization())
    }
}

mod local;
mod own;
#[cfg(test)]
mod tests;
