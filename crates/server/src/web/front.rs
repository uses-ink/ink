//! What a web server does for writers' own domains.

use std::sync::Arc;
use std::time::Duration;

use axum::http::uri::PathAndQuery;
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use disk::Error;
use exn::ResultExt;
use headers::{HeaderMapExt, StrictTransportSecurity};
use model::{Front, Route};

use super::Web;
use super::home::Whose;
use crate::front::Proof;

/// By which of its names a site is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum By {
    /// ink's domain, or a handle under it.
    Ink,
    /// A writer's own domain.
    Front,
    /// The other name of a pair, which is only a way to this one.
    Twin(Front),
    /// A writer's own domain that was not looked at yet since the server started.
    Unseen,
}

impl Web {
    pub(super) const YEAR: Duration = Duration::from_hours(365 * 24);
    const WEEK: Duration = Duration::from_hours(7 * 24);

    /// The same, serving the sites of writers who have a domain of their own at those too.
    #[must_use]
    pub fn fronted(mut self, proof: Arc<Proof>) -> Self {
        self.proof = Some(proof);
        self
    }

    /// What proves writers' domains, when they may have one.
    pub(crate) fn proof(&self) -> Option<&Arc<Proof>> {
        self.proof.as_ref()
    }

    /// Whose site is asked for at a host, and by which of its names.
    pub(super) fn whose(&self, host: &str) -> exn::Result<Option<(Whose, By)>, Error> {
        if self.domain.at_host(host) {
            return Ok(Some((Whose::Ink, By::Ink)));
        }
        if let Some(handle) = self.domain.handle(host) {
            return Ok(Some((Whose::Writer(handle), By::Ink)));
        }
        let Some((proof, name)) = self.proof.as_ref().zip(Self::named(host)) else { return Ok(None) };
        let read = || Error::Read { path: self.layout.names() };
        if let Some(handle) = proof.unseen(&name).or_raise(read)? {
            return Ok(Some((Whose::Writer(handle), By::Unseen)));
        }
        let found = proof.whose(&name).or_raise(read)?;
        Ok(found.map(|(handle, onto)| (Whose::Writer(handle), onto.map_or(By::Front, By::Twin))))
    }

    /// The domain a host may be: it is the same in capitals and with a dot at its end; any other spelling is no name.
    fn named(host: &str) -> Option<Front> {
        Front::sent(&host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase())
    }

    /// The answer at a host where nobody's site is. Where writers may have domains, one that leads here is told what
    /// every name without a site is told, whoever had it before; `None` without ink's own pages.
    pub(super) fn stranger(&self, host: &str, headers: &HeaderMap, uri: &Uri) -> exn::Result<Option<Response>, Error> {
        if self.proof.is_some() && Self::named(host).is_some() {
            return self.nobody(true, headers, uri);
        }
        Ok(Some(Self::nowhere()))
    }

    /// Said to who asks by no name a site could be at.
    pub(super) fn nowhere() -> Response {
        Self::plain(StatusCode::NOT_FOUND, "no site lives here")
    }

    /// What is said by some names in place of the site: none for those that show it.
    pub(super) fn instead(&self, by: &By, uri: &Uri) -> Option<Response> {
        match by {
            By::Twin(name) => Some(self.onward(name, uri)),
            By::Unseen => Some(self.later()),
            By::Ink | By::Front => None,
        }
    }

    /// Sends who asked at one name of a pair to the other, at the same path and with what they search for.
    /// Temporary, for a writer may turn the pair round, and a browser that remembered the way would go in circles.
    fn onward(&self, name: &Front, uri: &Uri) -> Response {
        let to = self.domain.front(name).and_then(|front| {
            let home = front.at(&Route::home()).to_string();
            let asked = uri.path_and_query().map_or(uri.path(), PathAndQuery::as_str);
            HeaderValue::from_str(&[home.trim_end_matches('/'), asked].concat()).ok()
        });
        let Some(to) = to else { return Self::plain(StatusCode::NOT_FOUND, "") };
        let mut response = Self::plain(StatusCode::TEMPORARY_REDIRECT, "");
        response.headers_mut().insert(header::LOCATION, to);
        self.secured(&mut response, true);
        response
    }

    /// Says to come back: the domain is being looked at, which takes moments.
    fn later(&self) -> Response {
        let mut response = Self::plain(StatusCode::SERVICE_UNAVAILABLE, "just started. try again in a few seconds\n");
        response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from(Proof::WAIT.as_secs()));
        self.secured(&mut response, true);
        response
    }

    /// A writer's own domain may move to a host without https, so a browser holds to it for a week and no more.
    pub(super) fn secured(&self, response: &mut Response, front: bool) {
        if self.domain.secure() {
            let long = if front { Self::WEEK } else { Self::YEAR };
            response.headers_mut().typed_insert(StrictTransportSecurity::excluding_subdomains(long));
        }
    }
}
