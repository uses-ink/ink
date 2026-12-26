use axum::http::{HeaderName, Method, StatusCode, header};

use super::Place;
use crate::reads::{Host, Page, Source};

/// What a browser says that opens something in a window.
const DEST: HeaderName = HeaderName::from_static("sec-fetch-dest");
const SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

#[test]
fn a_page_someone_opens_is_counted_and_nothing_else_is() {
    let place = Place::new();
    let opened = (DEST, "document");
    let from = |from| [opened.clone(), (header::REFERER, from)];
    for more in [from("https://www.News.test/x?y"), from("https://wren.uses.ink/a/"), from("no address at all")] {
        assert_eq!(place.ask("wren.uses.ink", "/", &more).status(), StatusCode::OK);
    }
    // What does not say that it is a window.
    place.ask("wren.uses.ink", "/", &[]);
    place.ask("wren.uses.ink", "/", &[(DEST, "empty")]);
    place.ask("wren.uses.ink", "/a/", std::slice::from_ref(&opened));
    place.send(&Method::HEAD, "wren.uses.ink", "/", std::slice::from_ref(&opened));
    let count = place.count();
    assert_eq!((count.site.all, count.pages.len(), count.own.all, count.lost.len()), (3, 1, 1, 0));
    assert_eq!(count.from.iter().map(|(host, _)| host.as_str()).collect::<Vec<_>>(), ["news.test"]);
}

#[test]
fn nothing_that_tells_who_someone_is_gets_written_down() {
    let place = Place::new();
    let told = [
        (header::REFERER, "http://192.168.1.77:8080/inbox/jane"),
        (header::USER_AGENT, "Mozilla/5.0 (X11; Linux x86_64) Secret/7"),
        (header::ACCEPT_LANGUAGE, "rm-CH"),
        (HeaderName::from_static("x-forwarded-for"), "203.0.113.9"),
        (header::COOKIE, "who=jane"),
        (DEST, "document"),
    ];
    place.ask("wren.uses.ink", "/?utm_id=jane", &told);
    place.ask("wren.uses.ink", "/", &[(DEST, "document"), (header::REFERER, "https://news.test/~jane?mail=jane")]);
    assert_eq!(place.count().site.all, 2);
    place.web.settle();
    let written = std::fs::read_to_string(place.layout.reads(&"wren".parse().unwrap())).unwrap();
    for no in ["jane", "192.168", "203.0", "rm-CH", "Secret", "Linux"] {
        assert!(!written.contains(no), "{no} is in {written}");
    }
}

#[test]
fn an_address_the_site_never_had_is_counted_by_where_it_came_from() {
    let place = Place::new();
    let ask = |path, more: &[_]| {
        let more = [&[(DEST, "document")], more].concat();
        assert_eq!(place.ask("wren.uses.ink", path, &more).status(), StatusCode::NOT_FOUND);
    };
    ask("/old/", &[(header::REFERER, "https://news.test/")]);
    ask("/own/", &[(header::REFERER, "https://wren.uses.ink/"), (SITE, "same-origin")]);
    ask("/quiet/", &[(SITE, "cross-site")]);
    ask("/typo/", &[(SITE, "none")]);
    place.ask("wren.uses.ink", "/wp-login.php", &[(header::REFERER, "https://news.test/")]);
    let count = place.count();
    let lost =
        count.lost.iter().map(|((page, from), count)| (page.is_some(), from.as_ref().map(Host::as_str), count.all));
    let nobody_had = [(false, Source::Own, 1), (false, Source::Unsaid, 2), (false, Source::Host("news.test"), 1)];
    assert_eq!(lost.collect::<Vec<_>>(), nobody_had);
    assert_eq!(count.missed.all, 0);
}

#[test]
fn a_feed_and_files_are_counted_as_what_they_are() {
    let place = Place::new();
    let feedly = (header::USER_AGENT, "Feedly/1.0 (+http://www.feedly.com/fetcher.html; 12 subscribers; )");
    let browser = (header::USER_AGENT, "Mozilla/5.0 (X11; Linux x86_64) Firefox/140.0");
    place.ask("wren.uses.ink", "/feed.xml", std::slice::from_ref(&feedly));
    place.ask("wren.uses.ink", "/feed.xml", &[browser.clone(), (DEST, "document")]);
    place.ask("wren.uses.ink", "/", std::slice::from_ref(&feedly));
    place.ask("wren.uses.ink", "/cv.pdf", &[browser.clone(), (DEST, "document")]);
    place.ask("wren.uses.ink", "/cv.pdf", &[browser, (DEST, "embed")]);
    let count = place.count();
    assert_eq!((count.feeds.len(), count.site.all), (1, 1));
    assert!(count.pages.get(&Page("/cv.pdf".parse().unwrap())).is_some());
}
