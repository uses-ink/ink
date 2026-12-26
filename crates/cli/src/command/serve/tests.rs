use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use model::{Artifacts, Fate, Guess, Media, Near, Problem, Report, Route};
use tokio::sync::watch;

use super::Serve;
use super::live::Live;

fn run<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(work)
}

fn ask(host: &'static str, path: &'static str) -> axum::response::Response {
    let mut site = Artifacts::within(1 << 10);
    site.put("/a/".parse::<Route>().unwrap(), Media::Html, b"a".to_vec()).unwrap();
    site.keep(Route::file("a.css"), Media::Css, *b"a").unwrap();
    let (_send, site) = watch::channel(Live::first(site));
    let headers = HeaderMap::from_iter([(header::HOST, HeaderValue::from_static(host))]);
    run(Serve::answer(site, 4747, &headers, &path.parse().unwrap()))
}

#[test]
fn the_preview_answers_this_machine_only() {
    assert_eq!(ask("localhost:4747", "/a/").status(), StatusCode::OK);
    assert_eq!(ask("evil.test:4747", "/a/").status(), StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(ask("localhost:80", "/a/").status(), StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(ask("localhost:4747", "/b/").status(), StatusCode::NOT_FOUND);
    let moved = ask("localhost:4747", "/a");
    assert_eq!(moved.headers().get(header::LOCATION).unwrap(), "/a/");
}

#[test]
fn a_page_asks_for_the_next_build_and_hears_of_it_once_there_is_one() {
    run(async {
        let (send, site) = watch::channel(Live::first(Artifacts::within(0)));
        let old = "/.ink/next".parse().unwrap();
        assert_eq!(
            Live::answer(site.clone(), &HeaderMap::new(), &old).await.unwrap().status(),
            StatusCode::OK,
            "a page of another run"
        );
        let uri = "/.ink/next?0".parse().unwrap();
        let same = HeaderMap::from_iter([(
            HeaderName::from_static("sec-fetch-site"),
            HeaderValue::from_static("same-origin"),
        )]);
        let other =
            HeaderMap::from_iter([(HeaderName::from_static("sec-fetch-site"), HeaderValue::from_static("cross-site"))]);
        let refused = Live::answer(site.clone(), &other, &uri).await.unwrap();
        assert_eq!(refused.status(), StatusCode::FORBIDDEN, "a page of another site");
        let mut asked = Box::pin(Live::answer(site, &same, &uri));
        tokio::select! { biased; _ = &mut asked => panic!("nothing was built"), () = tokio::task::yield_now() => {} }
        send.send_modify(|live| live.follow(Live::first(Artifacts::within(0))));
        assert_eq!(asked.await.unwrap().status(), StatusCode::OK);
    });
}

#[test]
fn only_a_previewed_page_may_run_a_script() {
    let policy = |response: &axum::response::Response| response.headers()["content-security-policy"].clone();
    assert!(policy(&ask("localhost:4747", "/a/")).to_str().unwrap().contains("script-src 'self'"));
    let published = site::Headers::of(Media::Html);
    assert!(published.iter().any(|(_, value)| value.contains("script-src 'none'")));
}

#[test]
fn what_is_wrong_is_shown_over_the_page_and_nowhere_published() {
    let mut live = Live::first(Artifacts::within(0));
    assert!(!String::from_utf8_lossy(&live.page(b"<p>")).contains("data-wrong"), "nothing is wrong");
    let why = exn::Exn::new(crate::error::Error::Build);
    live.fail(super::wrong::Wrong::of(&why));
    let page = String::from_utf8_lossy(&live.page(b"<p>")).into_owned();
    assert!(page.contains("data-wrong") && page.contains("cli.build"), "{page}");
    assert_eq!(live.build, 1, "open pages ask again");
}

#[test]
fn a_setting_or_a_picture_that_does_nothing_is_shown_too() {
    let mut report = Report::default();
    let settings: model::Path = "_ink.toml".parse().unwrap();
    report.add(settings, Fate::Private, vec![Problem::SettingsUnused.into()]);
    let writing: model::Path = "a.md".parse().unwrap();
    let missing = Problem::PictureMissing(Guess { written: "bike.png".to_owned(), near: Near::default() });
    let alt = Problem::PictureAlt(None);
    report.add(writing, Fate::Hidden, vec![missing.into(), alt.into()]);
    let shown: Vec<_> = super::wrong::Wrong::noted(&report).iter().map(|wrong| wrong.text().to_owned()).collect();
    assert_eq!(shown.len(), 2, "{shown:?}");
    assert!(shown[0].starts_with("_ink.toml\n") && shown[1].contains("bike.png"), "{shown:?}");
}

#[test]
fn a_save_has_a_page_asked_for_again_and_not_what_its_name_says_is_the_same() {
    let kept = |path| ask("localhost:4747", path).headers()[header::CACHE_CONTROL].clone();
    assert_eq!(kept("/a/"), "no-store");
    assert_eq!(kept("/a.css"), "max-age=31536000, immutable");
}
