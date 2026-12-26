//! What a page costs to answer, how much of that is counting that it was read, and what it costs to write that down.

use std::sync::Arc;

use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, header};
use axum::response::Response;
use camino::Utf8PathBuf;
use disk::{Boot, Pack, Squeeze};
use divan::Bencher;
use ink_server::{Layout, Web};
use jiff::Timestamp;
use model::Artifacts;
use tokio::runtime::{Builder, Runtime};

/// A server with a site of so many pages, of which the first is asked for.
struct Place {
    _temp: tempfile::TempDir,
    web: Arc<Web>,
    runtime: Runtime,
}

impl Place {
    const PAGES: usize = 100;

    /// None when it could not be made.
    fn new() -> Option<Self> {
        let temp = tempfile::tempdir().ok()?;
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).ok()?);
        let mut site = Artifacts::within(1 << 20);
        for page in 0..Self::PAGES {
            site.page(format!("/{page}/").parse().ok()?, format!("<p>{page}</p>")).ok()?;
        }
        let mut pack = Pack::open(layout.site(&"wren".parse().ok()?), Squeeze::default(), Boot::now()).ok()?;
        pack.take(site).ok()?;
        pack.settle(None).ok()?;
        let web = Arc::new(Web::new(
            layout,
            "https://uses.ink".parse().ok()?,
            || Timestamp::UNIX_EPOCH,
            std::num::NonZeroU32::MAX,
        ));
        let runtime = Builder::new_multi_thread().worker_threads(1).enable_time().build().ok()?;
        Some(Self { _temp: temp, web, runtime })
    }

    /// Someone comes to a page from a link; `None` when that is no request.
    fn follow(&self, page: usize, from: &str, dest: &'static str) -> Option<Response> {
        let agent = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";
        let headers = HeaderMap::from_iter([
            (header::HOST, HeaderValue::from_static("wren.uses.ink")),
            (header::REFERER, HeaderValue::from_str(from).ok()?),
            (header::USER_AGENT, HeaderValue::from_static(agent)),
            (HeaderName::from_static("sec-fetch-dest"), HeaderValue::from_static(dest)),
            (HeaderName::from_static("sec-fetch-site"), HeaderValue::from_static("cross-site")),
        ]);
        let uri = format!("/{page}/").parse().ok()?;
        let answer = self.runtime.block_on(self.web.answer(&Method::GET, headers, uri));
        answer.status().is_success().then_some(answer)
    }
}

const LINK: &str = "https://news.ycombinator.com/";

/// `document` is counted as a read, `empty` is not; after so many others came from a host each.
#[divan::bench(args = [("empty", 0), ("document", 0), ("document", 2000)], sample_count = 2000)]
fn answer(bencher: Bencher<'_, '_>, (dest, others): (&'static str, usize)) {
    let place = Place::new();
    for other in 0..others {
        let from = format!("https://{other}.example.org/");
        let page = other % Place::PAGES;
        assert!(place.as_ref().and_then(|place| place.follow(page, &from, "document")).is_some(), "it is no request");
    }
    let ask = || place.as_ref()?.follow(0, LINK, dest);
    assert!(ask().is_some(), "there is no page to answer with");
    bencher.bench_local(ask);
}

/// Writes one read down, for a site with this many hosts that led to each of its pages.
#[divan::bench(args = [1, 20], sample_count = 200)]
fn settle(bencher: Bencher<'_, '_>, hosts: usize) {
    let place = Place::new();
    let settle = || {
        let Place { web, runtime, .. } = place.as_ref()?;
        runtime.block_on(async { web.tally(std::future::ready(())).await });
        Some(())
    };
    for (page, host) in (0..Place::PAGES).flat_map(|page| (0..hosts).map(move |host| (page, host))) {
        let from = format!("https://{host}.example.org/");
        assert!(place.as_ref().and_then(|place| place.follow(page, &from, "document")).is_some(), "it is no request");
    }
    assert!(settle().is_some(), "nothing is written down");
    bencher.bench_local(|| {
        let answer = place.as_ref()?.follow(0, LINK, "document");
        settle();
        answer
    });
}

fn main() {
    divan::main();
}
