use std::sync::Arc;

use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::response::Response;
use disk::Error;
use headers::{HeaderMapExt, Host};
use model::Why;

use super::Web;
use super::front::By;
use super::home::Own;

impl Web {
    /// After how many seconds one who found no page had better ask again.
    const AGAIN: &str = "10";

    /// The answer to one request.
    pub async fn answer(self: &Arc<Self>, method: &Method, headers: HeaderMap, uri: Uri) -> Response {
        if !matches!(*method, Method::GET | Method::HEAD) {
            let mut response = Self::plain(StatusCode::METHOD_NOT_ALLOWED, "a site is only read");
            response.headers_mut().insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
            return response;
        }
        if uri.path() == Self::HEALTH {
            // Writers' sites are up whatever became of ink's own, so nobody is to be sent to another server.
            return Self::plain(StatusCode::OK, self.own.borrow().health());
        }
        let mut own = self.own.subscribe();
        let late = (*own.borrow_and_update() == Own::Coming).then(|| (headers.clone(), uri.clone()));
        let mut found = self.look(method, headers, uri).await;
        if found.is_none()
            && let Some((headers, uri)) = late
            && let Ok(_wait) = self.waits.try_acquire()
            && own.changed().await.is_ok()
        {
            found = self.look(method, headers, uri).await;
        }
        found.unwrap_or_else(|| {
            let mut response = Self::plain(StatusCode::SERVICE_UNAVAILABLE, "ink's own pages are not here yet");
            response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(Self::AGAIN));
            response
        })
    }

    /// The same as things are now; `None` when ink's own site is to answer, and is not there.
    async fn look(self: &Arc<Self>, method: &Method, headers: HeaderMap, uri: Uri) -> Option<Response> {
        let Some(host) = headers.typed_get::<Host>() else { return Some(Self::nowhere()) };
        let web = Arc::clone(self);
        let head = *method == Method::HEAD;
        let work = tokio::task::spawn_blocking(move || {
            let Some((whose, by)) = web.whose(host.hostname())? else {
                return web.stranger(host.hostname(), &headers, &uri);
            };
            if let Some(response) = web.instead(&by, &uri) {
                return Ok(Some(response));
            }
            web.find(&whose, by == By::Front, &headers, &uri, head)
        });
        match work.await {
            Ok(Ok(found)) => found,
            // It is on its way to be built again.
            Ok(Err(error)) if matches!(*error, Error::Garbled { .. }) => {
                tracing::error!(error = %Why::of(&error), "a site is broken, and is built again");
                let mut response = Self::plain(StatusCode::SERVICE_UNAVAILABLE, "this site is being built again");
                response.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static(Self::AGAIN));
                Some(response)
            }
            Ok(Err(error)) => {
                tracing::error!(error = %Why::of(&error), "a site could not be read");
                Some(Self::plain(StatusCode::INTERNAL_SERVER_ERROR, "ink could not read this site"))
            }
            Err(error) => {
                tracing::error!(%error, "answering a request failed");
                Some(Self::plain(StatusCode::INTERNAL_SERVER_ERROR, "ink could not read this site"))
            }
        }
    }
}
