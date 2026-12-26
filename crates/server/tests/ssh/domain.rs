//! A writer's own domain, as they meet it over ssh and their readers over http.

#[path = "domain/refused.rs"]
mod refused;
#[path = "domain/start.rs"]
mod start;
#[path = "domain/zone.rs"]
mod zone;

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};

use crate::seat::Seat;
use crate::town::Town;
pub use zone::Zone;

/// What a reader gets who asks `host` for `path`. A town has no pages of ink's own, so a name without a site is to be
/// asked for again.
fn read(town: &Town, host: &str, path: &str) -> (StatusCode, HeaderMap, String) {
    town.runtime.block_on(async {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
        let response = town.web.answer(&Method::GET, headers, path.parse().unwrap()).await;
        let (parts, body) = response.into_parts();
        let body = to_bytes(body, 1 << 20).await.unwrap();
        (parts.status, parts.headers, String::from_utf8(body.to_vec()).unwrap())
    })
}

#[test]
fn a_writer_adds_a_domain_reads_their_site_there_and_gives_it_back() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["2026-12-01-gears.md"], b"Teeth.\n").ok());
    let feed = town.page("wren", "/feed.xml");

    let none = town.ssh("wren", &["domain"], b"");
    assert!(none.ok() && none.out.contains("domain add blog.example.com"), "{}{}", none.out, none.err);
    let added = town.ssh("wren", &["domain", "add", "Blog.Example.com"], b"");
    assert!(added.ok(), "{}", added.err);
    insta::assert_snapshot!("domain-add", added.out);
    let waits = town.ssh("wren", &["domain"], b"");
    assert!(waits.out.contains("is not there yet") && waits.out.contains("no record yet"), "{}", waits.out);
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::SERVICE_UNAVAILABLE);

    zone.point("blog.example.com", Some("wren.localhost"));
    let live = town.ssh("wren", &["domain"], b"");
    assert!(live.ok() && live.out.contains("http://blog.example.com/ is your site"), "{}{}", live.out, live.err);
    let canonical = "<link rel=\"canonical\" href=\"http://blog.example.com/gears/\">";
    for host in ["blog.example.com", "wren.localhost"] {
        let (status, headers, page) = read(&town, host, "/gears/");
        assert_eq!(status, StatusCode::OK, "{host}");
        assert!(page.contains(canonical), "{host}: {page}");
        assert!(!headers.contains_key(header::LOCATION), "{host} sends nobody elsewhere");
    }
    // The feed is read at the domain, and every post is the one it was.
    let ids = |feed: &str| -> Vec<String> {
        feed.split("<id>").skip(1).filter_map(|rest| rest.split_once("</id>").map(|(id, _)| id.to_owned())).collect()
    };
    let moved = town.page("wren", "/feed.xml");
    assert!(moved.contains("href=\"http://blog.example.com/gears/\""), "{moved}");
    assert_eq!(ids(&moved), ids(&feed));
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    // Another build may have taken the file up first: the reply then names the site, and not the file's page.
    assert!(sent.err.contains("http://blog.example.com/"), "{}", sent.err);

    let mut visit = Seat::new(&town, "wren", "xterm-256color");
    visit.see("blog.example.com/ is live");
    visit.press("c").see("copy http://blog.example.com/");
    visit.press("2").see("2026-12-01-gears.md");
    visit.press("c").see("copy http://blog.example.com/gears/");
    visit.press("\r").see("http://blog.example.com/gears/");
    drop(visit);

    let gone = town.ssh("wren", &["domain", "remove"], b"");
    assert!(gone.ok() && gone.out.contains("now delete the blog.example.com record"), "{}{}", gone.out, gone.err);
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::SERVICE_UNAVAILABLE);
    assert!(read(&town, "wren.localhost", "/gears/").2.contains("href=\"http://wren.localhost/gears/\">"));
    let again = town.ssh("wren", &["domain", "remove"], b"");
    assert!(!again.ok() && again.err.contains("no such domain to remove"), "{}", again.err);
}

#[test]
fn a_domain_that_stops_pointing_here_is_said_at_the_next_upload() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    zone.point("blog.example.com", Some("wren.localhost"));
    assert!(town.ssh("wren", &["domain", "add", "blog.example.com"], b"").ok());
    assert!(town.ssh("wren", &["domain"], b"").out.contains("is your site"));
    zone.point("blog.example.com", Some("elsewhere.example.net"));
    let quiet = town.ssh("wren", &["domain"], b"");
    assert!(
        quiet.out.contains("stopped pointing here") && quiet.out.contains("points to elsewhere.example.net now"),
        "{}",
        quiet.out
    );
    assert!(read(&town, "wren.localhost", "/hi/").2.contains("href=\"http://wren.localhost/hi/\">"));
    let sent = town.ssh("wren", &["hi.md"], b"Hi again.\n");
    assert!(sent.err.contains("blog.example.com stopped pointing here"), "{}", sent.err);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains("domain says why"), "{}", status.out);
    let left = town.ssh("wren", &["leave", "wren"], b"");
    assert!(left.out.contains("now delete the records of blog.example.com"), "{}", left.out);
}

#[test]
fn a_name_ink_does_not_take_says_the_way_on() {
    let town = Town::with(|host| host.dns = Some(Zone::default()));
    for (name, says) in [
        ("example.com", "add www.example.com"),
        ("co.uk", "no domain name"),
        ("10.0.0.1", "that is a number"),
        ("ftp://blog.example.com", "no domain name"),
    ] {
        let done = town.ssh("wren", &["domain", "add", name], b"");
        assert!(!done.ok() && done.err.contains(says), "{name}: {}{}", done.out, done.err);
    }
    let mistyped = town.ssh("wren", &["domain", "drop"], b"");
    assert!(!mistyped.ok() && mistyped.err.contains("domain takes add <name>, remove, or nothing"), "{}", mistyped.err);
    assert!(town.ssh("wren", &["help"], b"").out.contains("a domain of your own"));
}

#[test]
fn a_server_with_no_domains_says_so_and_takes_none() {
    let town = Town::new();
    for words in [&["domain"][..], &["domain", "add", "blog.example.com"], &["domain", "remove"]] {
        let done = town.ssh("wren", words, b"");
        assert!(
            !done.ok() && done.err.contains("no domains of your own here. your site is at http://wren.localhost/"),
            "{words:?}: {}{}",
            done.out,
            done.err
        );
    }
    assert!(!town.ssh("wren", &["help"], b"").out.contains("a domain of your own"));
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::NOT_FOUND);
}

#[test]
fn a_bare_name_is_shown_its_records_where_the_host_takes_them() {
    let zone = Zone { bare: true, ..Zone::default() };
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let added = town.ssh("wren", &["domain", "add", "example.com"], b"");
    assert!(added.ok(), "{}", added.err);
    insta::assert_snapshot!("domain-add-bare", added.out);
    insta::assert_snapshot!("domain-waits-bare", town.ssh("wren", &["domain"], b"").out);
}

#[test]
fn another_name_leaves_the_served_one_up_and_the_host_taking_it_is_told() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    zone.point("blog.example.com", Some("wren.localhost"));
    assert!(town.ssh("wren", &["domain", "add", "blog.example.com"], b"").ok());
    insta::assert_snapshot!("domain-live", town.ssh("wren", &["domain"], b"").out);
    let other = town.ssh("wren", &["domain", "add", "notes.example.com"], b"");
    assert!(other.out.contains("blog.example.com stays up until this one is found"), "{}", other.out);
    assert_eq!(read(&town, "blog.example.com", "/hi/").0, StatusCode::OK);
    insta::assert_snapshot!("domain-next", town.ssh("wren", &["domain"], b"").out);

    ink_server::Fronts::new(town.layout()).block("example.com", jiff::Timestamp::UNIX_EPOCH).unwrap();
    let told = town.ssh("wren", &["domain"], b"");
    insta::assert_snapshot!("domain-taken", told.out);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains("blog.example.com was taken back"), "{}", status.out);
    let sent = town.ssh("wren", &["hi.md"], b"Hi again.\n");
    assert!(sent.err.contains("blog.example.com was taken back. domain says why"), "{}", sent.err);
    assert_eq!(read(&town, "blog.example.com", "/hi/").0, StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn where_domains_are_on_the_settings_say_how_to_ask_for_one() {
    let with = Town::with(|host| host.dns = Some(Zone::default())).ssh("wren", &["settings"], b"").out;
    assert!(with.contains("a domain of your own"), "{with}");
    let without = Town::new().ssh("wren", &["settings"], b"").out;
    assert!(!without.contains("a domain of your own"), "{without}");
}
