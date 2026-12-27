use std::sync::Arc;
use std::time::Duration;

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use camino::Utf8PathBuf;
use disk::{Boot, Pack, Squeeze};
use jiff::Timestamp;
use model::{Artifacts, Findable, Media, Route, Titled, Worded};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::layout::Layout;
use crate::reads::Count;
use crate::web::proxy::Proxy;
use crate::web::{Allowance, Hall, Web};

const ALLOWANCE: Allowance = Allowance { share: 20, wait: Duration::from_secs(5), room: 9, most: 1 << 20 };

/// A server with one site, `wren`, that says `oil` on one page.
struct Place {
    _temp: tempfile::TempDir,
    layout: Layout,
    web: Arc<Web>,
}

impl Place {
    fn new(allowance: Allowance) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
        let web = Web::new(
            layout.clone(),
            "https://uses.ink".parse().unwrap(),
            || Timestamp::UNIX_EPOCH,
            std::num::NonZeroU32::MAX,
        );
        let place = Self { _temp: temp, layout, web: Arc::new(web.searching(allowance)) };
        place.publish(true, |_| {});
        place
    }

    fn publish(&self, searched: bool, more: impl Fn(&mut Artifacts)) {
        let mut site = Artifacts::within(1 << 20);
        site.page("/a/".parse().unwrap(), "<p>oil</p>".to_owned()).unwrap();
        more(&mut site);
        let titled = Titled { title: "Chains".to_owned(), date: None, lang: None };
        let page =
            Worded { titled, head: "Chains\n\n".to_owned().into(), body: Some(Arc::new("oil\n".to_owned().into())) };
        let masthead = serde_json::json!({
            "address": "https://wren.uses.ink", "title": "wren", "look": "quiet", "lang": null, "credit": null,
            "feed": false, "icon": null, "menu": [],
        });
        site.findable = searched.then(|| Findable {
            masthead: serde_json::from_value(masthead).unwrap(),
            pages: [("/a/".parse().unwrap(), page)].into(),
        });
        let cheap = Squeeze { brotli: 1, gzip: 1 };
        let mut pack = Pack::open(self.layout.site(&"wren".parse().unwrap()), cheap, Boot::now()).unwrap();
        pack.take(site).unwrap();
        pack.settle(None).unwrap();
    }

    async fn ask(&self, method: Method, host: &str, path: &str, reader: &str) -> Option<Response> {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        headers.insert("x-forwarded-for", HeaderValue::from_str(reader).unwrap());
        let reader = Proxy::default().reader([127, 0, 0, 1].into(), &headers);
        self.web.search(reader, &method, &headers, &path.parse().unwrap()).await
    }
}

async fn body(response: Response) -> String {
    String::from_utf8(to_bytes(response.into_body(), 1 << 20).await.unwrap().to_vec()).unwrap()
}

fn hall(connections: usize) -> Hall {
    Hall { connections, silence: Duration::from_secs(60), proxy: None, parting: Duration::ZERO }
}

#[tokio::test]
async fn a_site_is_searched_at_its_own_name_and_nowhere_else() {
    let place = Place::new(ALLOWANCE);
    let ask = |path| place.ask(Method::GET, "wren.uses.ink", path, "192.0.2.1");
    let page = ask("/search/?q=oil").await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let said: Vec<_> =
        page.headers().iter().map(|(name, value)| format!("{name}: {}", value.to_str().unwrap())).collect();
    insta::assert_snapshot!(said.join("\n"));
    assert!(body(page).await.contains("href=\"/a/#:~:text=oil\""));
    assert!(!body(ask("/search/").await.unwrap()).await.contains("/a/"));
    let moved = ask("/search?q=a%20b").await.unwrap();
    assert_eq!(
        (moved.status(), moved.headers()[header::LOCATION].to_str().unwrap()),
        (StatusCode::TEMPORARY_REDIRECT, "/search/?q=a%20b")
    );
    assert!(ask("/searches/").await.is_none() && ask("/a/").await.is_none());
    for host in ["uses.ink", "robin.uses.ink", "wren.evil.test"] {
        assert!(place.ask(Method::GET, host, "/search/?q=oil", "192.0.2.1").await.is_none(), "{host}");
    }
    assert!(place.ask(Method::POST, "wren.uses.ink", "/search/", "192.0.2.1").await.is_none());
    let head = place.ask(Method::HEAD, "wren.uses.ink", "/search/?q=oil", "192.0.2.1").await.unwrap();
    assert!(!body(head).await.contains("/a/"), "a head searches nothing");
    let counted = place.web.reads.of(&"wren".parse().unwrap()).unwrap();
    assert_eq!(counted, Count::default(), "nor is any of it counted");
}

#[tokio::test]
async fn a_site_or_a_server_may_be_without() {
    let ask = async |place: &Place, path| place.ask(Method::GET, "wren.uses.ink", path, "192.0.2.1").await.is_some();
    assert!(!ask(&Place::new(Allowance { share: 0, ..ALLOWANCE }), "/search/?q=oil").await);
    let place = Place::new(ALLOWANCE);
    assert!(ask(&place, "/search/").await);
    place.publish(true, |site| site.page(Route::search(), "<p>mine</p>".to_owned()).unwrap());
    assert!(!ask(&place, "/search/").await && !ask(&place, "/search").await, "the writer's own goes first");
    place.publish(true, |site| site.put(Route::file("search"), Media::Text, b"mine".to_vec()).unwrap());
    assert!(!ask(&place, "/search").await);
    place.publish(false, |_| {});
    assert!(!ask(&place, "/search/").await);
}

#[tokio::test(start_paused = true)]
async fn who_cannot_be_answered_is_told_when_to_come_again() {
    let place = Place::new(ALLOWANCE);
    let queue = Arc::clone(&place.web.searches.as_ref().unwrap().queue);
    let held = queue.enter(&"robin".parse().unwrap(), None).await.unwrap();
    let late = place.ask(Method::GET, "wren.uses.ink", "/search/?q=oil", "192.0.2.1").await.unwrap();
    assert_eq!(
        (late.status(), late.headers()[header::RETRY_AFTER].to_str().unwrap()),
        (StatusCode::SERVICE_UNAVAILABLE, "5")
    );
    assert_eq!(late.headers()[header::CACHE_CONTROL], "no-store");
    let page = body(late).await;
    assert!(page.contains("value=\"oil\"") && !page.contains("/a/"), "{page}");
    drop(held);
    // They wait for five seconds each time, and the one before took as long.
    tokio::time::sleep(ALLOWANCE.wait * 5).await;
    let page = place.ask(Method::GET, "wren.uses.ink", "/search/?q=oil", "192.0.2.1").await.unwrap();
    assert_eq!(page.status(), StatusCode::OK);
}

#[tokio::test]
async fn who_goes_away_gives_up_their_turn() {
    let place = Place::new(ALLOWANCE);
    let queue = Arc::clone(&place.web.searches.as_ref().unwrap().queue);
    let held = queue.enter(&"robin".parse().unwrap(), None).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    let served = Arc::clone(&place.web).serve(listener, hall(9), std::future::pending());
    let served = tokio::spawn(served);
    let mut reader = tokio::net::TcpStream::connect(at).await.unwrap();
    reader.write_all(b"GET /search/?q=oil HTTP/1.1\r\nHost: wren.uses.ink\r\n\r\n").await.unwrap();
    while queue.waiting() == 0 {
        tokio::task::yield_now().await;
    }
    drop(reader);
    while queue.waiting() > 0 {
        tokio::task::yield_now().await;
    }
    drop(held);
    let mut reader = tokio::net::TcpStream::connect(at).await.unwrap();
    let asked = b"GET /search/?q=oil HTTP/1.1\r\nHost: wren.uses.ink\r\nConnection: close\r\n\r\n";
    reader.write_all(asked).await.unwrap();
    let mut answer = String::new();
    reader.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200") && answer.contains("/a/"), "{answer}");
    served.abort();
}

#[tokio::test]
async fn readers_who_search_hold_up_no_page() {
    const CONNECTIONS: usize = 32;
    let place = Place::new(Allowance { room: CONNECTIONS / 2, ..ALLOWANCE });
    let queue = Arc::clone(&place.web.searches.as_ref().unwrap().queue);
    let _held = queue.enter(&"wren".parse().unwrap(), None).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = listener.local_addr().unwrap();
    let served = tokio::spawn(Arc::clone(&place.web).serve(listener, hall(CONNECTIONS), std::future::pending()));
    let ask = async |path: &str| {
        let mut reader = tokio::net::TcpStream::connect(at).await.unwrap();
        let asked = format!("GET {path} HTTP/1.1\r\nHost: wren.uses.ink\r\nConnection: close\r\n\r\n");
        reader.write_all(asked.as_bytes()).await.unwrap();
        reader
    };
    let mut searching = tokio::task::JoinSet::new();
    for _ in 0..CONNECTIONS * 3 / 2 {
        let mut reader = ask("/search/?q=oil").await;
        searching.spawn(async move { reader.read_to_string(&mut String::new()).await });
    }
    // Those there is no room for are sent away, and only then are their seats free.
    for _ in 0..CONNECTIONS {
        let away = tokio::time::timeout(ALLOWANCE.wait / 2, searching.join_next()).await;
        away.expect("whoever has no room is told at once").unwrap().unwrap().unwrap();
    }
    let mut page = ask("/a/").await;
    let mut answer = String::new();
    tokio::time::timeout(ALLOWANCE.wait / 2, page.read_to_string(&mut answer))
        .await
        .expect("nobody waits to read")
        .unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
    served.abort();
}
