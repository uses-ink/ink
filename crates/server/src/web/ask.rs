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
        found.unwrap_or_else(|| Self::again("ink's own pages are not here yet"))
    }

    /// The same as things are now; `None` when ink's own site is to answer, and is not there.
    async fn look(self: &Arc<Self>, method: &Method, headers: HeaderMap, uri: Uri) -> Option<Response> {
        let Some(host) = headers.typed_get::<Host>() else { return Some(Self::nowhere()) };
        let web = Arc::clone(self);
        let head = *method == Method::HEAD;
        let found = Self::aside(move || {
            let Some((whose, by)) = web.whose(host.hostname())? else {
                return web.stranger(host.hostname(), &headers, &uri);
            };
            if let Some(response) = web.instead(&by, &uri) {
                return Ok(Some(response));
            }
            web.find(&whose, by == By::Front, &headers, &uri, head)
        });
        found.await.unwrap_or_else(Some)
    }

    /// What comes of reading a site where it holds up nobody, or the answer that it could not be read. A broken one is on
    /// its way to be built again.
    pub(super) async fn aside<T: Send + 'static>(
        work: impl FnOnce() -> exn::Result<T, Error> + Send + 'static,
    ) -> Result<T, Response> {
        match tokio::task::spawn_blocking(work).await {
            Ok(Ok(done)) => return Ok(done),
            Ok(Err(error)) if matches!(*error, Error::Garbled { .. }) => {
                tracing::error!(error = %Why::of(&error), "a site is broken, and is built again");
                return Err(Self::again("this site is being built again"));
            }
            Ok(Err(error)) => tracing::error!(error = %Why::of(&error), "a site could not be read"),
            Err(error) => tracing::error!(%error, "answering a request failed"),
        }
        Err(Self::plain(StatusCode::INTERNAL_SERVER_ERROR, "ink could not read this site"))
    }
}
