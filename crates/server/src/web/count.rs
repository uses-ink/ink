use std::time::Duration;

use axum::http::{HeaderMap, StatusCode, Uri, header};
use axum::response::Response;
use disk::Published;
use model::{Handle, Route};

use super::Web;

impl Web {
    /// How long what was read is only in memory.
    const SETTLE: Duration = Duration::from_mins(1);
    /// The most bytes of a host name. Any reader can send a longer one, and all that are kept are written down.
    const NAME: usize = 253;

    /// Notes that a page of a writer was read, when that is what this answer from `site` is.
    pub(super) fn count(&self, handle: &Handle, site: &Published, headers: &HeaderMap, uri: &Uri, response: &Response) {
        if !matches!(response.status(), StatusCode::OK | StatusCode::NOT_MODIFIED) || !self.reads(headers) {
            return;
        }
        let Some(route) = Route::asked(uri.path()) else { return };
        if site.get(&route).is_some_and(|item| item.page) {
            let from = Self::from(headers).filter(|host| !self.theirs(handle, host));
            self.reads.note(handle, &route, from);
        }
    }

    /// Whether a host is another name of the same writer's site, which is no one who sends readers.
    fn theirs(&self, handle: &Handle, host: &str) -> bool {
        let front = self.proof().and_then(|proof| proof.fronts.served(handle).ok().flatten());
        self.domain.handle(host).as_ref() == Some(handle) || front.is_some_and(|front| front.as_str() == host)
    }

    /// Whether someone opens it to read. A browser says so of what it opens in a window, but only to a site it can trust;
    /// programs that go through pages say nothing of the kind.
    fn reads(&self, headers: &HeaderMap) -> bool {
        headers.get("sec-fetch-dest").map_or(!self.domain.secure(), |shown| shown == "document")
    }

    /// The host whose link led here; `None` when that is not said, is longer than a name, or is the site itself.
    fn from(headers: &HeaderMap) -> Option<String> {
        let from = headers.get(header::REFERER)?.to_str().ok()?.parse::<Uri>().ok()?;
        let host = from.host().filter(|host| host.len() <= Self::NAME)?.to_lowercase();
        let own = headers.get(header::HOST)?.to_str().ok()?.parse::<Uri>().ok()?;
        if own.host().is_some_and(|own| own.eq_ignore_ascii_case(&host)) {
            return None;
        }
        Some(host.strip_prefix("www.").map_or_else(|| host.clone(), str::to_owned))
    }

    /// Writes down what was read, now and then, until `stop` is done.
    pub async fn tally(&self, stop: impl Future<Output = ()>) {
        tokio::pin!(stop);
        loop {
            let stopped = tokio::select! { () = &mut stop => true, () = tokio::time::sleep(Self::SETTLE) => false };
            tokio::task::block_in_place(|| self.reads.settle());
            if stopped {
                return;
            }
        }
    }
}
