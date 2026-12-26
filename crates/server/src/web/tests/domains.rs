//! What a writer's own domain is answered with.

use std::net::IpAddr;
use std::sync::Arc;

use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use futures_util::future::BoxFuture;
use jiff::Timestamp;
use model::Address;
use russh::keys::PrivateKey;
use ssh_key::private::Ed25519Keypair;

use super::own::ROOM;
use super::{Place, Web, body, run, says};
use crate::front::{Fronts, Issue, Lost, Proof, Rules};
use crate::keys::Account;
use crate::web::front::By;
use crate::writers::Writers;

/// A DNS where every name leads to robin.
#[derive(Debug)]
struct Leads;

impl crate::front::Dns for Leads {
    fn cname<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        Box::pin(std::future::ready(Ok(Some("robin.uses.ink".to_owned()))))
    }

    fn addresses<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>> {
        Box::pin(std::future::ready(Ok(Vec::new())))
    }

    fn text<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Box::pin(std::future::ready(Ok(Vec::new())))
    }

    fn caa<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

/// A server of `place` where writers may have domains, with ink's own pages.
fn fronted(place: &Place) -> (Arc<Proof>, Arc<Web>) {
    let hours = std::time::Duration::from_hours;
    let rules = Rules {
        bare: false,
        account: None,
        issuer: "letsencrypt.org".to_owned(),
        most: 5,
        weekly: 5,
        every: hours(1),
        patience: hours(3),
        grace: hours(720),
        wait: hours(1),
    };
    let ink: Address = "https://uses.ink".parse().unwrap();
    let fronts = Fronts::new(place.layout.clone());
    let proof = Arc::new(Proof::new(fronts, ink.clone(), rules, Arc::new(Leads), || Timestamp::UNIX_EPOCH));
    let web = Web::new(place.layout.clone(), ink.clone(), || Timestamp::UNIX_EPOCH, std::num::NonZeroU32::MAX)
        .fronted(Arc::clone(&proof));
    let here = ::home::Here {
        gate: model::Gate::new(&ink, 22),
        domain: ink,
        github: false,
        contact: None,
        domains: None,
        print: "SHA256:x".to_owned(),
        room: ROOM,
    };
    place.layout.furnish(&here).unwrap();
    (proof, Arc::new(web))
}

/// Has robin's site at `name`.
fn proven(proof: &Proof, name: &str) {
    let robin = "robin".parse().unwrap();
    proof.add(&robin, name).unwrap();
    run(proof.look(&robin, std::time::Duration::ZERO)).unwrap();
}

/// What a reader is told who asks for `/` at a host.
fn told(web: &Arc<Web>, host: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    headers.insert(header::HOST, HeaderValue::from_str(host).unwrap());
    let response = run(web.answer(&Method::GET, headers, "/".parse().unwrap()));
    (response.status(), response.headers().clone(), body(response))
}

#[test]
fn a_stranger_learns_nothing_of_whose_a_domain_was() {
    let place = Place::new();
    let (proof, web) = fronted(&place);
    let writers = Writers::new(place.layout.clone());
    let key = PrivateKey::from(Ed25519Keypair::from_seed(&[1; 32])).public_key().clone();
    writers.admit(&Account { handle: "robin".parse().unwrap(), key }).unwrap();
    for name in ["gone.example.com", "taken.example.com"] {
        proven(&proof, name);
        assert_eq!(proof.ask(&format!("domain={name}")), StatusCode::OK);
        if name.starts_with("gone") {
            assert_eq!(proof.fronts.remove(name, Timestamp::UNIX_EPOCH).unwrap().len(), 1);
        } else {
            assert_eq!(proof.fronts.block(name, Timestamp::UNIX_EPOCH).unwrap().len(), 1);
        }
    }
    proven(&proof, "blog.example.com");
    let robin = "robin".parse().unwrap();
    let kept = proof.fronts.book(&robin).unwrap();
    writers.close(&robin).unwrap();
    let never = told(&web, "never.example.com");
    let same = |name: &str, why: &str| {
        assert!(told(&web, name) == never, "{why}: {:?}", told(&web, name));
        assert_eq!(proof.ask(&format!("domain={name}")), StatusCode::NOT_FOUND, "{why}");
    };
    same("gone.example.com", "removed");
    same("taken.example.com", "blocked");
    same("blog.example.com", "closed");
    // The domain of one who is closed may stay on the books for a while, when another is changing them.
    proof.fronts.keep(&robin, &kept).unwrap();
    proof.fronts.hold(&"blog.example.com".parse().unwrap(), &robin).unwrap();
    same("blog.example.com", "closed, and not yet freed");
    assert_eq!(never.0, StatusCode::NOT_FOUND);
    assert!(never.2 == told(&web, "nobody.uses.ink").2, "the one page of every name without a site");
}

#[test]
fn a_domain_with_no_site_is_held_to_https_for_a_week_at_most() {
    let place = Place::new();
    let (proof, web) = fronted(&place);
    proven(&proof, "blog.example.com");
    let mut headers = HeaderMap::new();
    headers.insert(header::HOST, HeaderValue::from_static("Blog.Example.com."));
    let response = run(web.answer(&Method::GET, headers, "/".parse().unwrap()));
    assert_eq!(says(&response, header::STRICT_TRANSPORT_SECURITY), "max-age=604800", "{}", response.status());
}

#[test]
fn a_link_at_a_writer_s_own_domain_is_one_on_their_own_site() {
    let place = Place::new();
    let (proof, web) = fronted(&place);
    proven(&proof, "blog.example.com");
    let theirs = |who: &str, host: &str| web.theirs(&who.parse().unwrap(), host);
    for host in ["blog.example.com", "Blog.Example.com.", "robin.uses.ink"] {
        assert!(theirs("robin", host) && !theirs("wren", host), "{host}");
    }
    assert!(!theirs("robin", "news.example.com"));
}

#[test]
fn who_searches_at_the_other_name_of_a_pair_types_it_once() {
    let place = Place::new();
    let (_, web) = fronted(&place);
    let twin = By::Twin("blog.example.com".parse().unwrap());
    let sent = web.instead(&twin, &"/search/?q=bottom+bracket".parse().unwrap()).unwrap();
    assert_eq!(says(&sent, header::LOCATION), "https://blog.example.com/search/?q=bottom+bracket");
}
