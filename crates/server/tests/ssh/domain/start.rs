//! What waits for the DNS when a server starts: a writer's own domain for its own first look, and nothing else.

use std::sync::Arc;
use std::time::Duration;

use axum::http::{StatusCode, header};
use tokio::time::Instant;

use super::{Zone, read};
use crate::town::Town;

#[test]
fn a_dns_that_never_answers_for_some_holds_up_nothing_else() {
    let zone = Zone::default();
    let town = Town::with(|host| host.dns = Some(zone.clone()));
    town.admit("robin", "robin");
    assert!(town.ssh("robin", &["hi.md"], b"Hi.\n").ok());
    let proof = Arc::clone(town.press.proof().unwrap());
    let dead: Vec<String> = ('a'..='p').map(|at| format!("dead{at}")).collect();
    let served = dead.iter().map(String::as_str).chain(["robin"]);
    for who in served {
        if who != "robin" {
            town.admit(who, who);
        }
        let (handle, name) = (who.parse().unwrap(), format!("{who}.example.com"));
        zone.point(&name, Some(&format!("{who}.localhost")));
        proof.add(&handle, &name).unwrap();
        town.runtime.block_on(proof.look(&handle, Duration::ZERO)).unwrap();
        assert_eq!(proof.ask(&format!("domain={name}")), StatusCode::OK, "{who}");
        if who != "robin" {
            zone.point(&name, Some(Zone::NEVER));
        }
    }

    // As a start does: from the call on, no domain is answered for before it was looked at.
    let watch = Arc::clone(&town.press).watch(std::future::pending()).unwrap();
    let (status, headers, _) = read(&town, "robin.example.com", "/hi/");
    assert_eq!((status, headers.contains_key(header::RETRY_AFTER)), (StatusCode::SERVICE_UNAVAILABLE, true));
    assert_eq!(proof.ask("domain=robin.example.com"), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(read(&town, "robin.localhost", "/hi/").0, StatusCode::OK, "a handle waits for nothing");

    let start = Instant::now();
    let watching = town.runtime.spawn(watch);
    while read(&town, "robin.example.com", "/hi/").0 != StatusCode::OK {
        assert!(start.elapsed() < Duration::from_secs(1), "another writer's domain waits for the dead ones");
        std::thread::yield_now();
    }
    assert!(town.ssh("robin", &["status"], b"").ok());
    assert!(start.elapsed() < Duration::from_secs(1), "ssh waits");
    assert_eq!(read(&town, "deada.example.com", "/").0, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(proof.ask("domain=deada.example.com"), StatusCode::SERVICE_UNAVAILABLE);
    watching.abort();
}
