//! What a web server does for writers' own domains.

use std::sync::Arc;
use std::time::Duration;

use axum::response::Response;
use disk::Error;
use exn::ResultExt;
use headers::{HeaderMapExt, StrictTransportSecurity};
use model::Front;

use super::Web;
use super::home::Whose;
use crate::front::Proof;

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

    /// Whose site is asked for at a host, and whether by a domain of their own.
    pub(super) fn whose(&self, host: &str) -> exn::Result<Option<(Whose, bool)>, Error> {
        if self.domain.at_host(host) {
            return Ok(Some((Whose::Ink, false)));
        }
        if let Some(handle) = self.domain.handle(host) {
            return Ok(Some((Whose::Writer(handle), false)));
        }
        let Some((proof, name)) = self.proof.as_ref().zip(host.parse::<Front>().ok()) else { return Ok(None) };
        let handle = proof.fronts.whose(&name).or_raise(|| Error::Read { path: self.layout.names() })?;
        Ok(handle.map(|handle| (Whose::Writer(handle), true)))
    }

    /// A writer's own domain may move to a host without https, so a browser holds to it for a week and no more.
    pub(super) fn secured(&self, response: &mut Response, front: bool) {
        if self.domain.secure() {
            let long = if front { Self::WEEK } else { Self::YEAR };
            response.headers_mut().typed_insert(StrictTransportSecurity::excluding_subdomains(long));
        }
    }
}
