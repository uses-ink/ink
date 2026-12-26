mod own;

use std::sync::Arc;

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use camino::Utf8PathBuf;
use disk::{Boot, Pack, Squeeze};
use jiff::Timestamp;
use model::{Artifacts, Hash, Media, Route};

use super::Web;
use crate::layout::Layout;

/// A server with one site, `wren`.
struct Place {
    _temp: tempfile::TempDir,
    layout: Layout,
    web: Arc<Web>,
}

impl Place {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
        let web = Arc::new(Web::new(layout.clone(), "https://uses.ink".parse().unwrap(), || Timestamp::UNIX_EPOCH));
        let place = Self { _temp: temp, layout, web };
        place.publish("one");
        place
    }

    fn publish(&self, text: &str) {
        let mut site = Artifacts::within(1 << 20);
        let page = |text: &str| format!("<p>{text}</p>").into_bytes();
        site.page(Route::home(), format!("<p>{text}</p>")).unwrap();
        site.put("/a/".parse().unwrap(), Media::Html, page("a")).unwrap();
        site.put(Route::file("404.html"), Media::Html, page("lost")).unwrap();
        site.keep(Route::stamped("x", Hash::of(b"font").stamp(), "woff2"), Media::Woff2, b"font".to_vec()).unwrap();
        let cheap = Squeeze { brotli: 1, gzip: 1 };
        let mut pack = Pack::open(self.layout.site(&"wren".parse().unwrap()), cheap, Boot::now()).unwrap();
        pack.take(site).unwrap();
        pack.settle(None).unwrap();
    }

    fn ask(&self, host: &str, path: &str, more: &[(HeaderName, &str)]) -> Response {
        self.send(&Method::GET, host, path, more)
    }

    fn send(&self, method: &Method, host: &str, path: &str, more: &[(HeaderName, &str)]) -> Response {
        let mut headers = HeaderMap::new();
        for (name, value) in [(header::HOST, host)].iter().chain(more) {
            headers.insert(name.clone(), HeaderValue::from_str(value).unwrap());
        }
        run(self.web.answer(method, headers, path.parse().unwrap()))
    }
}

fn run<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(work)
}

fn body(response: Response) -> Vec<u8> {
    run(to_bytes(response.into_body(), 1 << 20)).unwrap().to_vec()
}

fn says(response: &Response, name: HeaderName) -> &str {
    response.headers().get(name).map_or("", |value| value.to_str().unwrap())
}

#[test]
fn a_site_lives_at_its_handle_and_nowhere_else() {
    let place = Place::new();
    let home = place.ask("wren.uses.ink", "/", &[]);
    assert_eq!(home.status(), StatusCode::OK);
    assert!(says(&home, header::CONTENT_SECURITY_POLICY).contains("script-src 'none'"));
    assert_eq!(says(&home, header::STRICT_TRANSPORT_SECURITY), "max-age=31536000");
    assert_eq!(body(home), b"<p>one</p>");
    for host in ["wren.evil.test", "..uses.ink"] {
        let nobody = place.ask(host, "/", &[]);
        assert_eq!(nobody.status(), StatusCode::NOT_FOUND, "{host}");
        assert_eq!(body(nobody), b"no site lives here", "{host}");
    }
}

#[test]
fn a_path_leads_to_a_file_a_page_or_the_page_for_nothing() {
    let place = Place::new();
    let moved = place.ask("wren.uses.ink", "/a", &[]);
    assert_eq!((moved.status(), says(&moved, header::LOCATION)), (StatusCode::TEMPORARY_REDIRECT, "/a/"));
    for path in ["/b/", "/pack", "/pack.next", "/index.html.br", "/../wren/", "/%2e%2e/files"] {
        let lost = place.ask("wren.uses.ink", path, &[]);
        assert_eq!(lost.status(), StatusCode::NOT_FOUND, "{path}");
        assert_eq!(body(lost), b"<p>lost</p>", "{path}");
    }
    assert_eq!(place.ask("WREN.uses.ink:443", "/", &[]).status(), StatusCode::OK);
    let sent = place.send(&Method::POST, "wren.uses.ink", "/", &[]);
    assert_eq!((sent.status(), says(&sent, header::ALLOW)), (StatusCode::METHOD_NOT_ALLOWED, "GET, HEAD"));
}

#[test]
fn a_browser_gets_the_copy_it_can_read_and_is_told_it_varies() {
    let place = Place::new();
    let zipped = place.ask("wren.uses.ink", "/", &[(header::ACCEPT_ENCODING, "gzip")]);
    assert_eq!(says(&zipped, header::CONTENT_ENCODING), "gzip");
    assert_eq!(says(&zipped, header::VARY), "accept-encoding");
    assert_eq!(says(&zipped, header::CACHE_CONTROL), "no-cache, public");
    assert_eq!(body(zipped).get(..2), Some([0x1f, 0x8b].as_slice()));
    let route = Route::stamped("x", Hash::of(b"font").stamp(), "woff2");
    let font = place.ask("wren.uses.ink", route.href(), &[(header::ACCEPT_ENCODING, "gzip")]);
    assert_eq!((says(&font, header::CONTENT_ENCODING), says(&font, header::VARY)), ("", ""));
    assert_eq!(says(&font, header::CACHE_CONTROL), "public, immutable, max-age=31536000");
}

#[test]
fn a_page_a_browser_has_is_not_sent_again_until_it_changes() {
    let place = Place::new();
    let br = (header::ACCEPT_ENCODING, "br");
    let first = place.ask("wren.uses.ink", "/", std::slice::from_ref(&br));
    let tag = says(&first, header::ETAG).to_owned();
    let again = |more: &[(HeaderName, &str)]| place.ask("wren.uses.ink", "/", more);
    let weak = format!("\"x\", W/{tag}");
    let same = again(&[br.clone(), (header::IF_NONE_MATCH, &weak)]);
    assert_eq!((same.status(), says(&same, header::ETAG)), (StatusCode::NOT_MODIFIED, tag.as_str()));
    assert_eq!(body(same), b"");
    let other = again(&[(header::IF_NONE_MATCH, &tag)]);
    assert_eq!(other.status(), StatusCode::OK, "other bytes, another tag");
    place.publish("two");
    assert_eq!(again(&[br, (header::IF_NONE_MATCH, &tag)]).status(), StatusCode::OK);
}

#[test]
fn a_tag_with_a_space_in_it_is_no_tag() {
    let place = Place::new();
    for had in [r#"" ""#, r#""a, b""#, r#"""#] {
        let answer = place.ask("wren.uses.ink", "/", &[(header::IF_NONE_MATCH, had)]);
        assert_eq!(answer.status(), StatusCode::OK, "{had}");
    }
}

#[test]
fn a_site_replaced_while_it_is_read_is_read_again() {
    let place = Place::new();
    assert_eq!(body(place.ask("wren.uses.ink", "/", &[])), b"<p>one</p>");
    place.publish("two");
    assert_eq!(body(place.ask("wren.uses.ink", "/", &[])), b"<p>two</p>");
}

#[test]
fn a_page_someone_opens_is_counted_and_nothing_else_is() {
    let place = Place::new();
    let dest = HeaderName::from_static("sec-fetch-dest");
    let opened = (dest.clone(), "document");
    let from = |from| [opened.clone(), (header::REFERER, from)];
    let long: &str = format!("https://{}.test/", "h".repeat(9000)).leak();
    for more in [from("https://www.News.test/x?y"), from("https://wren.uses.ink/a/"), from("no address at all")] {
        assert_eq!(place.ask("wren.uses.ink", "/", &more).status(), StatusCode::OK);
    }
    place.ask("wren.uses.ink", "/", &from(long));
    place.ask("wren.uses.ink", "/", &[]);
    place.ask("wren.uses.ink", "/", &[(dest, "empty")]);
    place.ask("wren.uses.ink", "/a/", std::slice::from_ref(&opened));
    place.ask("wren.uses.ink", "/gone/", std::slice::from_ref(&opened));
    place.send(&Method::HEAD, "wren.uses.ink", "/", std::slice::from_ref(&opened));
    let count = place.web.reads.of(&"wren".parse().unwrap()).unwrap();
    assert_eq!((count.all(), count.pages.len()), (4, 1));
    assert_eq!(count.from.into_keys().collect::<Vec<_>>(), ["news.test"]);
}
