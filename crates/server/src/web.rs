mod accept;
mod ask;
mod broken;
mod count;
mod front;
mod home;
mod opened;
mod readers;
mod reply;
mod seated;
#[cfg(test)]
mod tests;

use std::sync::{Arc, RwLock};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use disk::{Boot, Error};
use jiff::Timestamp;
use model::{Address, Keep, Lead, Media, Route};
use tokio::sync::{Semaphore, watch};
use tokio::time::Instant;
use tracing::Level;

use crate::front::Proof;
use crate::layout::Layout;
use crate::reads::Reads;
use crate::took::ms;
use broken::Broken;
use home::{Own, Whose};
use opened::Opened;
use reply::Asked;
use seated::Seats;

/// The web server: ink's own site at the domain, and every writer's at `<handle>.<domain>`.
///
/// It speaks plain HTTP and stands behind something that ends TLS.
#[derive(Debug)]
pub struct Web {
    layout: Layout,
    domain: Address,
    /// When this system was started: a site from before may have been cut off by that.
    boot: Option<Boot>,
    /// What proves writers' domains; none when the host lets them have none.
    proof: Option<Arc<Proof>>,
    open: RwLock<Opened>,
    /// The sites that are to be built again.
    broken: Broken,
    /// What became of ink's own pages: who asks for one while they are on their way waits.
    own: watch::Sender<Own>,
    /// How many more may wait for them.
    waits: Semaphore,
    /// How often each site is read.
    pub reads: Reads,
}

impl Web {
    /// Where the server says that it answers, at every name. It tells nothing else. No folder makes a page there.
    pub const HEALTH: &str = "/.well-known/health";

    /// A server of the sites in `layout`, which live under `domain`. `clock` tells it the time.
    #[must_use]
    pub fn new(layout: Layout, domain: Address, clock: fn() -> Timestamp) -> Self {
        let reads = Reads::new(layout.clone(), clock);
        Self {
            layout,
            domain,
            boot: Boot::now(),
            proof: None,
            open: RwLock::default(),
            broken: Broken::default(),
            own: watch::Sender::default(),
            waits: Semaphore::new(0),
            reads,
        }
    }

    /// Answers requests on `listener`, over at most `most` connections at once, to readers who may take nothing
    /// for as long as `silence`, until `stop` is done, then for at most `parting` those already begun.
    ///
    /// # Errors
    /// When the listener fails.
    pub async fn serve(
        self: Arc<Self>,
        listener: tokio::net::TcpListener,
        most: usize,
        silence: Duration,
        stop: impl Future<Output = ()> + Send + 'static,
        parting: Duration,
    ) -> std::io::Result<()> {
        let answer = |State(web): State<Arc<Self>>, method: Method, headers: HeaderMap, uri: Uri| async move {
            // Who reads is not in the log, nor what follows a `?`, which may be anything, nor a path that is none.
            let asked = tracing::enabled!(Level::DEBUG)
                .then(|| (Instant::now(), headers.get(header::HOST).cloned(), Route::asked(uri.path())));
            let response = web.answer(&method, headers, uri).await;
            if let Some((start, host, route)) = asked {
                let (status, took_ms) = (response.status().as_u16(), ms(start.elapsed()));
                let path = route.as_ref().map(Route::logged);
                tracing::debug!(%method, ?host, path, status, took_ms, "read");
            }
            response
        };
        let app = Router::new().fallback(answer).with_state(self);
        let (tell, told) = tokio::sync::oneshot::channel::<()>();
        let stop = async {
            stop.await;
            drop(tell);
        };
        let late = async {
            let _ = told.await;
            tokio::time::sleep(parting).await;
        };
        tokio::select! {
            done = axum::serve(Seats::new(listener, most, silence), app).with_graceful_shutdown(stop) => done,
            () = late => Ok(()),
        }
    }

    /// The file at the path, a redirect to the page it names without its slash, or the site's own 404 page;
    /// what ink says of a name without a site when there is none. `front` says it was asked for at a writer's own
    /// domain. A writer's page that is read is counted, but not when only its `head` is asked for.
    fn find(
        &self,
        whose: &Whose,
        front: bool,
        headers: &HeaderMap,
        uri: &Uri,
        head: bool,
    ) -> exn::Result<Option<Response>, Error> {
        let Some(site) = self.site(whose)? else { return self.nobody(front, headers, uri) };
        if matches!(whose, Whose::Writer(handle) if self.doubts(handle)) {
            return Ok(Some(Self::again()));
        }
        let asked = Asked { headers, whose: whose.clone(), site };
        let mut response = match Route::lead(uri.path(), |route| asked.site.get(route).is_some()) {
            Some(Lead::Here(route)) if !Self::lost(whose, &route) => asked.file(StatusCode::OK, &route)?,
            Some(Lead::Page(page)) => {
                // Percent-encoded, so it is a value HTTP can carry.
                let Ok(to) = HeaderValue::from_str(page.href()) else {
                    tracing::error!(%page, "an address http cannot carry");
                    return Ok(Some(Self::plain(StatusCode::INTERNAL_SERVER_ERROR, "ink could not name this page")));
                };
                let mut response = Self::plain(StatusCode::TEMPORARY_REDIRECT, "");
                response.headers_mut().insert(header::LOCATION, to);
                response
            }
            _ => asked.file(StatusCode::NOT_FOUND, &site::Missing::route())?,
        };
        self.secured(&mut response, front);
        if let (Whose::Writer(handle), false) = (whose, head) {
            self.count(handle, &asked.site, headers, uri, &response);
        }
        Ok(Some(response))
    }

    /// Whether the page there is one of those that say nothing is.
    fn lost(whose: &Whose, route: &Route) -> bool {
        *route == site::Missing::route() || (*whose == Whose::Ink && *route == ::home::Home::nobody())
    }

    /// The page for a name with no site, and the files it needs, from ink's own site; `None` without one.
    fn nobody(&self, front: bool, headers: &HeaderMap, uri: &Uri) -> exn::Result<Option<Response>, Error> {
        let Some(site) = self.site(&Whose::Ink)? else { return Ok(None) };
        let asked = Asked { headers, whose: Whose::Ink, site };
        // A file named by what it holds is the same one at every name.
        let part = Route::asked(uri.path());
        let part = part.filter(|route| asked.site.get(route).is_some_and(|entry| entry.keep == Keep::Forever));
        let mut response = match part {
            Some(route) => asked.file(StatusCode::OK, &route)?,
            None => asked.file(StatusCode::NOT_FOUND, &::home::Home::nobody())?,
        };
        self.secured(&mut response, front);
        // The rules are a file of ink's own, which is not at this name.
        response.headers_mut().remove("speculation-rules");
        Ok(Some(response))
    }

    /// What is said of a site that is on its way to be built again.
    fn again() -> Response {
        let mut response = Self::plain(StatusCode::SERVICE_UNAVAILABLE, "this site is being built again");
        response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(Self::AGAIN));
        response
    }

    fn plain(status: StatusCode, text: &'static str) -> Response {
        let mut response = Response::new(Body::from(text));
        *response.status_mut() = status;
        for (name, value) in site::Headers::of(Media::Text) {
            response.headers_mut().insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        response
    }
}
