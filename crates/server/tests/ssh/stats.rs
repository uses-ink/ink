//! What a writer hears of those who read them.

use axum::http::{HeaderMap, HeaderValue, Method, header};

use crate::town::Town;

/// Someone opens a page, after a link at `from`.
fn open(town: &Town, path: &str, from: &'static str) {
    let headers = [(header::HOST, "wren.localhost"), (header::REFERER, from)];
    let headers = headers.map(|(name, value)| (name, HeaderValue::from_static(value)));
    let asked = town.web.answer(&Method::GET, HeaderMap::from_iter(headers), path.parse().unwrap());
    assert!(town.runtime.block_on(asked).status().is_success(), "{path}");
}

#[test]
fn stats_say_which_pages_are_read_and_from_where() {
    let town = Town::new();
    let none = town.ssh("wren", &["stats"], b"");
    assert!(none.ok() && none.out.contains("nobody has opened"), "{}", none.err);
    for name in ["hi.md", "b.md"] {
        assert!(town.ssh("wren", &[name], b"Hi.\n").ok());
    }
    for _ in 0..10 {
        open(&town, "/hi/", "https://news.test/");
    }
    open(&town, "/b/", "http://wren.localhost/");
    insta::assert_snapshot!(town.ssh("wren", &["stats"], b"").out);
    let status = town.ssh("wren", &[], b"").out;
    assert!(status.contains("11 reads in 30 days"), "{status}");
}
