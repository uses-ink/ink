use std::future::{Ready, ready};

use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use headers::{HeaderMapExt, Host};
use model::{Artifact, Findable, Keep, Lead, Media, Route};
use site::Query;
use tokio::sync::watch;

use super::Serve;
use super::lan::Lan;
use super::live::Live;

impl Serve {
    /// That a browser keeps nothing of it.
    const NOT: &str = "no-store";

    /// The file at the request's path, a redirect to the page it names without its slash, or the 404 page.
    /// A request naming another host is refused, so a page elsewhere cannot read the preview through DNS
    /// rebinding. On the network, who does not bring the key is refused too.
    pub(super) async fn answer(
        site: watch::Receiver<Live>,
        lan: Option<&Lan>,
        port: u16,
        headers: &HeaderMap,
        uri: &Uri,
    ) -> Response {
        let ours = headers.typed_get::<Host>().is_some_and(|host| {
            // A browser leaves the port out when it is the one of plain HTTP.
            let named = match lan {
                None => matches!(host.hostname(), "localhost" | "127.0.0.1" | "[::1]"),
                Some(lan) => host.hostname().parse() == Ok(lan.network.ip),
            };
            named && host.port().unwrap_or(80) == port
        });
        if !ours {
            // On a network, the wrong name is told no more than the wrong key.
            return match lan {
                None => Self::plain(StatusCode::MISDIRECTED_REQUEST, "ink serves this preview to localhost only"),
                Some(_) => Lan::nothing(),
            };
        }
        if let Some(refused) = lan.and_then(|lan| lan.stops(port, headers, uri)) {
            return refused;
        }
        if let Some(own) = Live::answer(site.clone(), headers, uri).await {
            return own;
        }
        let live = site.borrow().clone();
        let site = &live.site;
        let searched = |route: &Route| site.findable.is_some() && *route == Route::search();
        match Route::lead(uri.path(), |route| site.get(route).is_some() || searched(route)) {
            Some(Lead::Here(route)) if searched(&route) => {
                if let Some(findable) = &site.findable {
                    return Self::search(findable, uri, &live);
                }
            }
            Some(Lead::Here(route)) if route != site::Missing::route() => {
                if let Some(artifact) = site.get(&route) {
                    return Self::file(StatusCode::OK, artifact, &live);
                }
            }
            Some(Lead::Page(page)) => {
                if let Ok(location) = HeaderValue::from_str(page.href()) {
                    let mut response = Self::plain(StatusCode::TEMPORARY_REDIRECT, "");
                    response.headers_mut().insert(header::LOCATION, location);
                    return response;
                }
            }
            _ => {}
        }
        // Nothing was ever built: what is wrong is all there is to show.
        if site.is_empty() && !live.wrong.is_empty() {
            return Self::html(StatusCode::OK, live.page(b"<!doctype html><title>ink serve</title>"));
        }
        match site.get(&site::Missing::route()) {
            Some(missing) => Self::file(StatusCode::NOT_FOUND, missing, &live),
            None => Self::plain(StatusCode::NOT_FOUND, "nothing here"),
        }
    }

    /// The answer, for pages of the preview alone to use.
    pub(super) fn ours(mut answer: Response) -> Ready<Response> {
        let policy = HeaderName::from_static("cross-origin-resource-policy");
        answer.headers_mut().insert(policy, HeaderValue::from_static("same-origin"));
        ready(answer)
    }

    pub(super) fn plain(status: StatusCode, text: &'static str) -> Response {
        let mut response = Response::new(Body::from(text));
        *response.status_mut() = status;
        response
    }

    fn file(status: StatusCode, artifact: &Artifact, live: &Live) -> Response {
        if artifact.media == Media::Html {
            return Self::html(status, live.page(&artifact.bytes));
        }
        // A page is asked for again after each save, but not what its name says is the same.
        let kept = match artifact.keep {
            Keep::Ask => Self::NOT,
            Keep::Forever => "max-age=31536000, immutable",
        };
        Self::sent(status, artifact.media, kept, artifact.bytes.to_vec())
    }

    /// The page the site is searched on, with what was asked for.
    fn search(findable: &Findable, uri: &Uri, live: &Live) -> Response {
        let Ok(page) = site::Search::of(&findable.masthead).answer(&Query::asked(uri.query()), findable, |_| true);
        let mut response = Response::new(Body::from(live.page(page.as_bytes())));
        for (name, value) in site::Headers::tried() {
            response.headers_mut().insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        response
    }

    fn html(status: StatusCode, page: Vec<u8>) -> Response {
        Self::sent(status, Media::Html, Self::NOT, page)
    }

    fn sent(status: StatusCode, media: Media, kept: &'static str, bytes: Vec<u8>) -> Response {
        let mut response = Response::new(Body::from(bytes));
        *response.status_mut() = status;
        let headers = response.headers_mut();
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(kept));
        for (name, value) in site::Headers::preview(media) {
            headers.insert(HeaderName::from_static(name), HeaderValue::from_static(value));
        }
        response
    }
}
