use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use disk::{Error, Published};
use headers::{HeaderMapExt, Host};
use model::{Handle, Masthead, Route};
use site::{Query, Search};

use super::Web;
use super::front::By;
use super::home::Whose;
use super::queue::{Allowance, Go, Queue, Seeker};
use crate::crowd::Place;

/// What answers those who search a writer's site.
#[derive(Debug)]
pub struct Searches {
    queue: Arc<Queue>,
    /// Whether it was said that a proxy does not say who reads.
    said: AtomicBool,
}

impl Searches {
    /// Says once that readers cannot be told apart.
    fn unknown(&self) {
        if !self.said.swap(true, Ordering::Relaxed) {
            tracing::warn!(
                "what stands before the server does not say who reads (X-Forwarded-For), so one reader can take every search of a site"
            );
        }
    }

    /// The page, once it is their turn.
    async fn answer(
        &self,
        reader: Option<Place>,
        method: &Method,
        uri: &Uri,
        (site, handle, masthead): (Arc<Published>, Handle, Masthead),
    ) -> Response {
        let query = if *method == Method::HEAD { Query::of("") } else { Query::asked(uri.query()) };
        if query.blank() {
            return Self::drawn(StatusCode::OK, Search::of(&masthead).blank(&query));
        }
        if reader.is_none() {
            self.unknown();
        }
        let Some(go) = self.queue.enter(&handle, reader.map(Seeker::Reader)).await else {
            let mut response = Self::drawn(StatusCode::SERVICE_UNAVAILABLE, Search::of(&masthead).busy(&query));
            response.headers_mut().insert(header::RETRY_AFTER, self.queue.allowance.wait.as_secs().into());
            return response;
        };
        let most = self.queue.allowance.most;
        let page = Web::aside(move || {
            // Until it is done, also for who went away meanwhile.
            let go = go;
            let Some(words) = site.words(most)? else { return Ok(None) };
            Search::of(&masthead).answer(&query, &words, |step| go.more(step)).map(Some)
        });
        match page.await {
            Ok(Some(page)) => Self::drawn(StatusCode::OK, page),
            Ok(None) => Web::plain(StatusCode::NOT_FOUND, "nothing here"),
            Err(failed) => failed,
        }
    }

    fn drawn(status: StatusCode, page: String) -> Response {
        let mut response = Response::new(Body::from(page));
        *response.status_mut() = status;
        for (name, value) in site::Headers::search() {
            response.headers_mut().insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        response
    }
}

/// The site someone searches.
struct Asked {
    site: Arc<Published>,
    handle: Handle,
    /// Whether it was asked for at the writer's own domain.
    front: bool,
    masthead: Masthead,
}

impl Web {
    /// The same, where sites are searched, and that takes so much and no more.
    #[must_use]
    pub fn searching(mut self, allowance: Allowance) -> Self {
        let on = allowance.share > 0;
        self.searches = on.then(|| Searches { queue: Queue::new(allowance), said: AtomicBool::new(false) });
        self
    }

    /// Whether anything is searched here.
    pub(crate) const fn searches(&self) -> bool {
        self.searches.is_some()
    }

    /// The turn of a writer to look through their folder, which is no quicker than a search of a site; `None` when it does not
    /// come in time.
    pub(crate) async fn turn(&self, handle: &Handle) -> Option<Go> {
        self.searches.as_ref()?.queue.enter(handle, Some(Seeker::Writer(handle.clone()))).await
    }

    /// The page a writer's site is searched on, with what was asked for; `None` when this is no request for one. What was
    /// typed is in no log, and that someone searched is not counted.
    pub(super) async fn search(
        self: &Arc<Self>,
        reader: Option<Place>,
        method: &Method,
        headers: &HeaderMap,
        uri: &Uri,
    ) -> Option<Response> {
        let searches = self.searches.as_ref().filter(|_| [Method::GET, Method::HEAD].contains(method))?;
        let asked = Route::asked(uri.path())?;
        let page = Route::search();
        if asked != page && asked.paged().as_ref() != Some(&page) {
            return None;
        }
        let host = headers.typed_get::<Host>()?;
        let (web, at) = (Arc::clone(self), asked.clone());
        let found = Self::aside(move || web.searched(host.hostname(), &at)).await;
        let Asked { site, handle, front, masthead } = match found {
            Ok(found) => found?,
            Err(failed) => return Some(failed),
        };
        let mut response = if asked == page {
            searches.answer(reader, method, uri, (site, handle, masthead)).await
        } else {
            let query = uri.query().map(|query| format!("?{query}")).unwrap_or_default();
            let mut response = Self::plain(StatusCode::TEMPORARY_REDIRECT, "");
            let to = HeaderValue::from_str(&format!("{}{query}", page.href())).ok()?;
            response.headers_mut().insert(header::LOCATION, to);
            response
        };
        self.secured(&mut response, front);
        Some(response)
    }

    /// The site of a writer at this host, if it is one that is searched `at` this route. A name that shows no site itself
    /// says of this page what it says of every other.
    fn searched(&self, host: &str, at: &Route) -> exn::Result<Option<Asked>, Error> {
        let Some((whose @ Whose::Writer(_), by @ (By::Ink | By::Front))) = self.whose(host)? else { return Ok(None) };
        // What a writer has there goes before it.
        let site = self.site(&whose)?.filter(|site| [at, &Route::search()].iter().all(|at| site.get(at).is_none()));
        let (Some(site), Whose::Writer(handle)) = (site, whose) else { return Ok(None) };
        Ok(site.masthead()?.map(|masthead| Asked { site, handle, front: by == By::Front, masthead }))
    }
}

#[cfg(test)]
mod tests;
