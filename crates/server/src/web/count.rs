use std::sync::Arc;
use std::time::Duration;

use axum::http::{HeaderMap, HeaderName, StatusCode, Uri, header};
use axum::response::Response;
use disk::{Item, Published};
use model::{Handle, Media, Route, Why};

use super::Web;
use super::home::Whose;
use crate::reads::{Fetcher, Hit, Named, Source};

/// What the browser says it does with the answer, and where the one who asks was.
const DEST: HeaderName = HeaderName::from_static("sec-fetch-dest");
const SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

impl Web {
    /// How long what was read is only in memory.
    pub(super) const SETTLE: Duration = Duration::from_mins(1);

    /// Notes what this request tells that is worth counting, if anything. The request is forgotten after that. `here` is what
    /// it was answered with, when it asked for something that is there.
    pub(super) fn count(
        &self,
        handle: &Handle,
        site: &Published,
        headers: &HeaderMap,
        uri: &Uri,
        here: Option<Route>,
        response: &Response,
    ) {
        let hit = match response.status() {
            StatusCode::NOT_FOUND => self.gone(handle, headers, uri),
            StatusCode::OK | StatusCode::NOT_MODIFIED => here.and_then(|route| self.read(handle, site, headers, route)),
            _ => None,
        };
        if let Some(hit) = hit {
            self.reads.note(handle, hit);
        }
    }

    /// Someone who opened an address where nothing is.
    fn gone<'r>(&self, handle: &Handle, headers: &'r HeaderMap, uri: &Uri) -> Option<Hit<'r>> {
        self.opened(headers).then(|| Some(Hit::Lost(Route::asked(uri.path())?, self.source(handle, headers))))?
    }

    /// Someone who opened something to read, or a program that asks for the feed.
    fn read<'r>(&self, handle: &Handle, site: &Published, headers: &'r HeaderMap, route: Route) -> Option<Hit<'r>> {
        let item = site.get(&route)?;
        if item.media == Media::Atom {
            let agent = Self::says(headers, &header::USER_AGENT)?;
            return Fetcher::read(agent).map(|(fetcher, many)| Hit::Feed(fetcher, many));
        }
        let read = Self::readable(item, &route) && self.opened(headers);
        read.then(|| Hit::Read(route, self.source(handle, headers)))
    }

    /// Whether it is something of the writer's that is read by itself: a page, a book, a picture someone clicked on.
    fn readable(item: &Item, route: &Route) -> bool {
        match item.media {
            // A draft is no page, for only its writer knows of it.
            Media::Html => item.page,
            Media::Text => *route != site::Robots::route(),
            Media::Css | Media::Atom | Media::Xml | Media::Rules | Media::Script | Media::Woff2 => false,
            Media::Csv
            | Media::Pdf
            | Media::Epub
            | Media::Jpeg
            | Media::Png
            | Media::Webp
            | Media::Avif
            | Media::Gif
            | Media::Svg => true,
        }
    }

    /// Whether a host is another name of the same writer's site, which is no one who sends readers.
    pub(super) fn theirs(&self, handle: &Handle, host: &str) -> bool {
        let whose = || {
            self.whose(host).unwrap_or_else(|error| {
                tracing::error!(error = %Why::of(&error), "whether a reader came from the same site is not known");
                None
            })
        };
        self.domain.holds(handle, host) || matches!(whose(), Some((Whose::Writer(whose), _)) if whose == *handle)
    }

    /// Whether someone opens it to read. A browser says so of what it opens in a window, but only to a site it can trust;
    /// programs that go through pages say nothing of the kind, but for those that steer a browser.
    fn opened(&self, headers: &HeaderMap) -> bool {
        Self::says(headers, &DEST).map_or(!self.domain.secure(), |shown| shown == "document")
    }

    /// Where they were. Only the host is looked at: what follows it may tell who they are.
    fn source<'r>(&self, handle: &Handle, headers: &'r HeaderMap) -> Source<Named<'r>> {
        let from = Self::says(headers, &header::REFERER).and_then(Named::linked);
        let here = Self::says(headers, &header::HOST).and_then(Named::asked);
        let own = |from: &str| here.is_some_and(|here| here.eq_ignore_ascii_case(from)) || self.theirs(handle, from);
        if Self::says(headers, &SITE) == Some("same-origin") || from.is_some_and(own) {
            return Source::Own;
        }
        from.and_then(Named::read).map_or(Source::Unsaid, Source::Host)
    }

    fn says<'h>(headers: &'h HeaderMap, name: &HeaderName) -> Option<&'h str> {
        headers.get(name)?.to_str().ok()
    }

    /// Writes down what was read since the last time. That may take long, so never on a thread that serves.
    pub fn settle(&self) {
        self.reads.settle(|handle, route| self.has(handle, route));
    }

    /// Writes down what was read, now and then, until `stop` is done.
    pub async fn tally(self: &Arc<Self>, stop: impl Future<Output = ()>) {
        tokio::pin!(stop);
        loop {
            let stopped = tokio::select! { () = &mut stop => true, () = tokio::time::sleep(Self::SETTLE) => false };
            let web = Arc::clone(self);
            if let Err(error) = tokio::task::spawn_blocking(move || web.settle()).await {
                tracing::error!(%error, "writing down what was read failed");
            }
            if stopped {
                return;
            }
        }
    }
}
