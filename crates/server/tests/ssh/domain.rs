//! A writer's own domain, as they meet it over ssh and their readers over http.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::body::to_bytes;
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use futures_util::future::{BoxFuture, ready};
use ink_server::{Dns, Fronts, Issue, Layout, Lost, Proof, Rules};
use model::Address;

use crate::seat::Seat;
use crate::town::Town;

/// A DNS of a test: the CNAME of each name.
#[derive(Debug, Clone, Default)]
pub struct Zone(Arc<Mutex<BTreeMap<String, String>>>);

impl Zone {
    pub fn point(&self, name: &str, to: Option<&str>) {
        let mut records = self.0.lock().unwrap();
        match to {
            Some(to) => records.insert(name.to_owned(), to.to_owned()),
            None => records.remove(name),
        };
    }

    /// What proves domains against it, with no patience at all: one wrong look makes a name quiet.
    pub fn proof(self, layout: Layout, ink: Address) -> Proof {
        let day = std::time::Duration::from_hours(24);
        let rules = Rules {
            account: None,
            issuer: "letsencrypt.org".to_owned(),
            most: 5,
            weekly: 5,
            every: day,
            patience: std::time::Duration::ZERO,
            grace: day,
        };
        Proof::new(Fronts::new(layout), ink, rules, Arc::new(self), || jiff::Timestamp::UNIX_EPOCH)
    }
}

impl Dns for Zone {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        Box::pin(ready(Ok(self.0.lock().unwrap().get(name).cloned())))
    }

    fn addressed<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<bool, Lost>> {
        Box::pin(ready(Ok(false)))
    }

    fn caa<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Box::pin(ready(Ok(None)))
    }
}

/// What a reader gets who asks `host` for `path`.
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
    assert!(waits.out.contains("is not there yet") && waits.out.contains("no record there yet"), "{}", waits.out);
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::NOT_FOUND);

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
    assert!(sent.err.contains("http://blog.example.com/hi/ in "), "{}", sent.err);

    let mut visit = Seat::new(&town, "wren", "xterm-256color");
    visit.see("blog.example.com/ is live");
    visit.press("c").see("copy http://blog.example.com/");
    visit.press("2").see("2026-12-01-gears.md");
    visit.press("c").see("copy http://blog.example.com/gears/");
    visit.press("\r").see("http://blog.example.com/gears/");
    drop(visit);

    let gone = town.ssh("wren", &["domain", "remove"], b"");
    assert!(gone.ok() && gone.out.contains("delete the CNAME of blog.example.com"), "{}{}", gone.out, gone.err);
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::NOT_FOUND);
    assert!(read(&town, "wren.localhost", "/gears/").2.contains("href=\"http://wren.localhost/gears/\">"));
    let again = town.ssh("wren", &["domain", "remove"], b"");
    assert!(!again.ok() && again.err.contains("no domain to remove"), "{}", again.err);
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
        quiet.out.contains("stopped pointing here") && quiet.out.contains("leads to elsewhere.example.net"),
        "{}",
        quiet.out
    );
    assert!(read(&town, "wren.localhost", "/hi/").2.contains("href=\"http://wren.localhost/hi/\">"));
    let sent = town.ssh("wren", &["hi.md"], b"Hi again.\n");
    assert!(sent.err.contains("blog.example.com stopped pointing here"), "{}", sent.err);
    let status = town.ssh("wren", &["status"], b"");
    assert!(status.out.contains("domain says why"), "{}", status.out);
    let left = town.ssh("wren", &["leave", "wren"], b"");
    assert!(left.out.contains("delete the CNAME of blog.example.com"), "{}", left.out);
}

#[test]
fn a_name_ink_does_not_take_says_the_way_on() {
    let town = Town::with(|host| host.dns = Some(Zone::default()));
    for (name, says) in [
        ("example.com", "add www.example.com"),
        ("10.0.0.1", "that is a number"),
        ("http://blog.example.com", "no https://"),
        ("blog.printer.local", "give one you own"),
    ] {
        let done = town.ssh("wren", &["domain", "add", name], b"");
        assert!(!done.ok() && done.err.contains(says), "{name}: {}{}", done.out, done.err);
    }
    let mistyped = town.ssh("wren", &["domain", "drop"], b"");
    assert!(!mistyped.ok() && mistyped.err.contains("domain takes add"), "{}", mistyped.err);
    assert!(town.ssh("wren", &["help"], b"").out.contains("a domain of your own"));
}

#[test]
fn a_server_with_no_domains_says_so_and_takes_none() {
    let town = Town::new();
    for words in [&["domain"][..], &["domain", "add", "blog.example.com"], &["domain", "remove"]] {
        let done = town.ssh("wren", words, b"");
        assert!(done.ok() && done.out.contains("gives writers no domains"), "{words:?}: {}{}", done.out, done.err);
    }
    assert!(!town.ssh("wren", &["help"], b"").out.contains("a domain of your own"));
    assert_eq!(read(&town, "blog.example.com", "/").0, StatusCode::NOT_FOUND);
}

#[test]
fn where_domains_are_on_the_settings_say_how_to_ask_for_one() {
    let with = Town::with(|host| host.dns = Some(Zone::default())).ssh("wren", &["settings"], b"").out;
    assert!(with.contains("a domain of your own"), "{with}");
    let without = Town::new().ssh("wren", &["settings"], b"").out;
    assert!(!without.contains("a domain of your own"), "{without}");
}
