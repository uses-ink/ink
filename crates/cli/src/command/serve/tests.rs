use std::sync::Arc;

use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use clap::{Args as _, FromArgMatches as _};
use model::{Artifacts, Fate, Guess, Media, Near, Problem, Report, Route};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::Serve;
use super::lan::Lan;
use super::live::Live;
use super::networks::Network;
use super::seats;

fn run<T>(work: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(work)
}

fn ask(host: &'static str, path: &'static str) -> axum::response::Response {
    let mut site = Artifacts::within(1 << 10);
    site.put("/a/".parse::<Route>().unwrap(), Media::Html, b"a".to_vec()).unwrap();
    site.keep(Route::file("a.css"), Media::Css, *b"a").unwrap();
    let (_send, site) = watch::channel(Live::first(site));
    let headers = HeaderMap::from_iter([(header::HOST, HeaderValue::from_static(host))]);
    run(Serve::answer(site, None, 4747, &headers, &path.parse().unwrap()))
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

#[test]
fn a_shared_preview_lets_in_who_brings_the_key_and_tells_all_others_nothing() {
    let preview = || Lan::on(Network { name: "wlan0".to_owned(), ip: "192.168.1.5".parse().unwrap() });
    let lan = preview();
    let ask = |host: &str, path: &str, cookie: Option<&str>| {
        let mut site = Artifacts::within(1 << 10);
        site.put("/a/".parse::<Route>().unwrap(), Media::Html, b"a".to_vec()).unwrap();
        let (_send, site) = watch::channel(Live::first(site));
        let mut headers = HeaderMap::from_iter([(header::HOST, HeaderValue::from_str(host).unwrap())]);
        headers.extend(cookie.map(|cookie| (header::COOKIE, HeaderValue::from_str(cookie).unwrap())));
        let path = path.parse().unwrap();
        let answer = Serve::answer(site, Some(&lan), 4747, &headers, &path);
        let (head, body) = run(answer).into_parts();
        (head.status, head.headers, run(axum::body::to_bytes(body, 1 << 10)).unwrap())
    };
    let host = "192.168.1.5:4747";
    let nothing = ask(host, "/a/", None);
    assert!(nothing.0 == StatusCode::NOT_FOUND && nothing.2.is_empty(), "{nothing:?}");
    let door = lan.door().href().to_owned();
    let key = door.strip_prefix("/.ink/key/");
    assert!(key.is_some_and(|key| key.len() == 16), "{door}");
    let wrong = preview().door().href().to_owned();
    for (host, path, cookie) in [
        (host, "/", None),
        (host, "/nothing", None),
        (host, "/.ink/next", None),
        (host, &*wrong, None),
        (host, "/a/", Some(format!("ink-4747={wrong}"))),
        (host, "/a/", Some(format!("ink-80={door}"))),
        ("localhost:4747", &*door, None),
        ("evil.test:4747", "/a/", Some(format!("ink-4747={door}"))),
        ("192.168.1.5:80", &*door, None),
    ] {
        assert_eq!(ask(host, path, cookie.as_deref()), nothing, "{host} {path} {cookie:?}");
    }
    let (status, headers, _) = ask(host, &door, None);
    assert_eq!((status, &headers[header::LOCATION]), (StatusCode::SEE_OTHER, &HeaderValue::from_static("/")));
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.ends_with("HttpOnly; SameSite=Lax"), "{cookie}");
    assert_eq!(ask(host, "/a/", cookie.split(';').next()).0, StatusCode::OK);
}

#[test]
fn open_asks_for_this_computers_address_which_holds_no_key() {
    let asked = Serve::augment_args(clap::Command::new("serve")).get_matches_from(["serve", "--open"]);
    let serve = Serve::from_arg_matches(&asked).unwrap();
    let lan = Lan::on(Network { name: "wlan0".to_owned(), ip: "192.168.1.5".parse().unwrap() });
    let opened = serve.greet(4747, Some(&lan), None, None).unwrap().map(|url| url.to_string());
    assert_eq!(opened.as_deref(), Some("http://localhost:4747/"));
}

#[tokio::test]
async fn an_answer_to_a_network_tells_nobody_elsewhere_where_it_came_from() {
    let lan = Arc::new(Lan::on(Network { name: "wlan0".to_owned(), ip: "192.168.1.5".parse().unwrap() }));
    let door = lan.door().href().to_owned();
    let (_send, site) = watch::channel(Live::first(Artifacts::within(1 << 10)));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(seats::serve(listener, Serve::app(site, 4747, Some(lan)), 1));
    let mut line = TcpStream::connect(address).await.unwrap();
    let ask = format!("GET {door} HTTP/1.1\r\nHost: 192.168.1.5:4747\r\nConnection: close\r\n\r\n");
    line.write_all(ask.as_bytes()).await.unwrap();
    let mut answer = String::new();
    line.read_to_string(&mut answer).await.unwrap();
    for header in ["referrer-policy: no-referrer", "cross-origin-resource-policy: same-origin"] {
        assert!(answer.contains(header), "{header}: {answer}");
    }
}
