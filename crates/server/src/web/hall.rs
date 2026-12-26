use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::connect_info::Connected;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, Method, StatusCode, Uri, header};
use axum::response::Response;
use axum::serve::IncomingStream;
use headers::{HeaderMapExt, RetryAfter};
use http_body::{Frame, SizeHint};
use ipnet::IpNet;
use model::{Route, Why};
use tokio::net::TcpListener;
use tokio::time::Instant;
use tracing::Level;

use super::Web;
use super::proxy::Proxy;
use super::readers::{Answer, Readers, Seat};
use super::seated::Seats;
use crate::took::ms;

/// How those who read are let in.
#[derive(Debug, Clone, Copy)]
pub struct Hall {
    /// The most who are answered at once.
    pub connections: usize,
    /// How long a reader may take nothing of what is sent to them.
    pub silence: Duration,
    /// Where what stands before the server connects from, if not from this machine.
    pub proxy: Option<IpNet>,
    /// How long an answer that is under way may go on once the server is to stop.
    pub parting: Duration,
}

/// The connection a request came over.
#[derive(Clone)]
struct Line {
    seat: Arc<Seat>,
    peer: SocketAddr,
}

impl Connected<IncomingStream<'_, Seats>> for Line {
    fn connect_info(stream: IncomingStream<'_, Seats>) -> Self {
        Self { seat: Arc::clone(stream.io().seat()), peer: *stream.remote_addr() }
    }
}

/// What is sent to a reader, who counts among those answered until all of it was handed over.
pub(super) struct Held {
    pub(super) body: Body,
    pub(super) answer: Answer,
}

impl http_body::Body for Held {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        ready!(self.answer.poll_next(cx));
        let next = ready!(Pin::new(&mut self.body).poll_frame(cx));
        self.answer.hold();
        Poll::Ready(next)
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

impl Web {
    /// Answers requests on `listener` until `stop` is done, and then those already begun for a while.
    ///
    /// # Errors
    /// When the listener fails.
    pub async fn serve(
        self: Arc<Self>,
        listener: TcpListener,
        hall: Hall,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> std::io::Result<()> {
        let readers = Readers::new(hall.connections);
        let proxy = Proxy(hall.proxy);
        let answer = move |State(web): State<Arc<Self>>,
                           ConnectInfo(line): ConnectInfo<Line>,
                           method: Method,
                           headers: HeaderMap,
                           uri: Uri| async move {
            // Who reads is not in the log, nor what follows a `?`, which may be anything, nor a path that is none.
            let asked = tracing::enabled!(Level::DEBUG)
                .then(|| (Instant::now(), headers.get(header::HOST).cloned(), Route::asked(uri.path())));
            let response = web.received(&line, proxy, &method, headers, uri).await;
            if let Some((start, host, route)) = asked {
                let (status, took_ms) = (response.status().as_u16(), ms(start.elapsed()));
                let path = route.as_ref().map(Route::logged);
                tracing::debug!(%method, ?host, path, status, took_ms, "read");
            }
            response
        };
        let app = Router::new().fallback(answer).with_state(Arc::clone(&self));
        let (tell, told) = tokio::sync::oneshot::channel::<()>();
        let stop = async {
            stop.await;
            drop(tell);
        };
        let late = async {
            let _ = told.await;
            tokio::time::sleep(hall.parting).await;
        };
        let seats = Seats::new(listener, Arc::clone(&readers), hall.silence);
        let served = axum::serve(seats, app.into_make_service_with_connect_info::<Line>());
        tokio::select! {
            done = served.with_graceful_shutdown(stop) => done,
            () = late => Ok(()),
            () = self.watch(&readers) => Ok(()),
        }
    }

    /// The answer to one request, when there is room for whoever sent it. Whoever asks how the server is always gets one:
    /// they are who sees that something is wrong.
    async fn received(
        self: &Arc<Self>,
        line: &Line,
        proxy: Proxy,
        method: &Method,
        headers: HeaderMap,
        uri: Uri,
    ) -> Response {
        if uri.path() == Self::HEALTH {
            return self.answer(method, headers, uri).await;
        }
        let Some(answer) = line.seat.ask(proxy.place(line.peer.ip(), &headers)) else {
            return Self::again("too many are reading right now: ask again in a few seconds");
        };
        let reader = proxy.reader(line.peer.ip(), &headers);
        let response = match self.search(reader, method, &headers, &uri).await {
            Some(response) => response,
            None => self.answer(method, headers, uri).await,
        };
        response.map(|body| Body::new(Held { body, answer }))
    }

    /// Says that there is no answer now, and when to ask again.
    pub(super) fn again(why: &'static str) -> Response {
        let mut response = Self::plain(StatusCode::SERVICE_UNAVAILABLE, why);
        response.headers_mut().typed_insert(RetryAfter::delay(Readers::AGAIN));
        response
    }

    /// Writes down for the host when there was no room for one more, now and then. It never ends.
    async fn watch(&self, readers: &Readers) {
        loop {
            tokio::time::sleep(Self::SETTLE).await;
            let Some(full) = readers.full() else { continue };
            let at = (self.clock)();
            if let Err(error) = tokio::task::block_in_place(|| self.layout.publish_full(&full.at(at))) {
                tracing::error!(error = %Why::of(&error), "that there was no room for readers is not written down");
            }
        }
    }
}
