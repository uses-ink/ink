#![no_main]
//! Any method, host, path and headers a reader sends: the answer is a page of the site asked for or a short word of
//! ink's own, and nobody is sent to another site.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

use std::num::NonZeroU32;
use std::sync::{Arc, LazyLock};

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use camino::Utf8PathBuf;
use disk::{Boot, Pack, Squeeze};
use ink_server::{Layout, Web};
use jiff::Timestamp;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use model::{Artifacts, Media, Route};
use tokio::runtime::{Builder, Runtime};

#[derive(Debug, Arbitrary)]
struct Request<'a> {
    method: u8,
    host: Host<'a>,
    path: &'a str,
    headers: Vec<(u8, &'a [u8])>,
}

#[derive(Debug, Arbitrary)]
enum Host<'a> {
    Writer,
    Ink,
    Any(&'a [u8]),
}

const PAGES: [&str; 3] = ["<p>one</p>", "<p>a</p>", "<p>lost</p>"];

struct Town {
    _temp: tempfile::TempDir,
    web: Arc<Web>,
    runtime: Runtime,
}

static TOWN: LazyLock<Town> = LazyLock::new(|| {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let [one, a, lost] = PAGES;
    let mut site = Artifacts::within(1 << 20);
    site.page(Route::home(), one.to_owned()).unwrap();
    site.put("/a b/".parse().unwrap(), Media::Html, a.as_bytes().to_vec()).unwrap();
    site.put(Route::file("404.html"), Media::Html, lost.as_bytes().to_vec()).unwrap();
    let cheap = Squeeze { brotli: 1, gzip: 1 };
    let mut pack = Pack::open(layout.site(&"wren".parse().unwrap()), cheap, Boot::now()).unwrap();
    pack.take(site).unwrap();
    pack.settle(None).unwrap();
    let web =
        Arc::new(Web::new(layout, "https://uses.ink".parse().unwrap(), || Timestamp::UNIX_EPOCH, NonZeroU32::MAX));
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    Town { _temp: temp, web, runtime }
});

const NAMES: [HeaderName; 6] =
    [header::HOST, header::ACCEPT_ENCODING, header::IF_NONE_MATCH, header::USER_AGENT, header::REFERER, header::RANGE];

fuzz_target!(|request: Request<'_>| {
    const METHODS: [Method; 4] = [Method::GET, Method::HEAD, Method::POST, Method::OPTIONS];
    let method = METHODS[usize::from(request.method) % METHODS.len()].clone();
    // What is no URI, or no header, is refused before ink hears of it.
    let Ok(uri) = request.path.parse::<Uri>() else { return };
    let host = match request.host {
        Host::Writer => Some(HeaderValue::from_static("wren.uses.ink")),
        Host::Ink => Some(HeaderValue::from_static("uses.ink")),
        Host::Any(bytes) => HeaderValue::from_bytes(bytes).ok(),
    };
    let mut headers = HeaderMap::new();
    headers.extend(host.map(|host| (header::HOST, host)));
    for (name, value) in request.headers.iter().take(8) {
        let name = NAMES[usize::from(*name) % NAMES.len()].clone();
        if let Ok(value) = HeaderValue::from_bytes(value) {
            headers.append(name, value);
        }
    }
    TOWN.runtime.block_on(async {
        let response = TOWN.web.answer(&method, headers, uri).await;
        let status = response.status();
        let known = [200, 304, 307, 404, 405, 503].map(|code| StatusCode::from_u16(code).unwrap());
        assert!(known.contains(&status), "{status}");
        if let Some(to) = response.headers().get(header::LOCATION) {
            let to = to.to_str().unwrap();
            assert!(to.starts_with('/') && !to.starts_with("//") && !to.starts_with("/\\"), "sent to {to}");
        }
        let packed = response.headers().contains_key(header::CONTENT_ENCODING);
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let ours =
            ["a site is only read", "no site lives here", "", "nothing here", "ink's own pages are not here yet"];
        let whole = PAGES.iter().chain(&ours).any(|page| page.as_bytes() == body);
        // A compressed copy is other bytes.
        assert!(whole || packed, "{:?}", String::from_utf8_lossy(&body));
    });
});
