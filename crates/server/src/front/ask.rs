//! What Caddy asks before it gets a certificate: `?domain=<name>`, and any 2xx is a yes.

use std::sync::Arc;

use axum::Router;
use axum::extract::{RawQuery, State};
use axum::http::StatusCode;
use model::{Front, Why};
use tokio::net::TcpListener;

use super::Proof;

impl Proof {
    /// Answers on `listener` until `stop` is done. It says yes only for a name that is served, from what is kept:
    /// whoever shakes hands with Caddy makes it ask, so it never looks in the DNS.
    ///
    /// # Errors
    /// When the listener fails.
    pub async fn answer(
        self: Arc<Self>,
        listener: TcpListener,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> std::io::Result<()> {
        let asked = |State(proof): State<Arc<Self>>, RawQuery(query): RawQuery| async move {
            tokio::task::spawn_blocking(move || proof.ask(query.as_deref().unwrap_or_default()))
                .await
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
        };
        let app = Router::new().fallback(asked).with_state(self);
        axum::serve(listener, app).with_graceful_shutdown(stop).await
    }

    /// The answer to one such question.
    #[must_use]
    pub fn ask(&self, query: &str) -> StatusCode {
        let name = url::form_urlencoded::parse(query.as_bytes()).find(|(key, _)| key == "domain");
        let Some(name) = name.and_then(|(_, name)| Front::sent(&name)) else { return StatusCode::NOT_FOUND };
        let answer = self.unseen(&name).and_then(|unseen| match unseen {
            Some(_) => Ok(StatusCode::SERVICE_UNAVAILABLE),
            None => Ok(if self.whose(&name)?.is_some() { StatusCode::OK } else { StatusCode::NOT_FOUND }),
        });
        match answer {
            Ok(status) => status,
            Err(error) => {
                tracing::error!(%name, error = %Why::of(&error), "whether a domain is served is not known");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }
    }
}
