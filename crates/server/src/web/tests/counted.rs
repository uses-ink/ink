//! What of a visit is kept.

use axum::http::{HeaderName, Method, StatusCode, header};

use super::Place;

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
