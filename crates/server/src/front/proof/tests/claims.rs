//! Attacks on a claim to a name, one each.

use std::time::Duration;

use axum::http::StatusCode;

use super::{BLOG, DAY, Host, clock, handle, pass};
use crate::front::{Found, Proof, State};

const APEX: &str = "example.com";
const WWW: &str = "www.example.com";
const NOTES: &str = "notes.example.com";
const OURS: &str = "192.0.2.1";
const OURS6: &str = "2001:db8::1";
const SITES: [&str; 3] = ["wren.uses.ink", "robin.uses.ink", "charlie.uses.ink"];

/// A host whose writers' names are at this server, and a zone where `APEX` names wren.
fn pointed() -> Host {
    let host = Host::new();
    for site in SITES {
        host.zone.address(site, &[OURS, OURS6]);
    }
    host.zone.address(APEX, &[OURS]);
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    host
}

fn asked(proof: &Proof, name: &str) -> StatusCode {
    proof.ask(&format!("domain={name}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn twin_of_bare_name_outlives_its_record_once_bare_is_off() {
    let host = pointed();
    host.zone.point(WWW, "wren.uses.ink");
    host.add("wren", WWW);
    host.look("wren").await;
    assert_eq!(asked(&host.proof, APEX), StatusCode::OK, "sanity: the twin is served");
    let mut rules = host.proof.rules.clone();
    rules.bare = false;
    let off = host.beside(rules);
    host.zone.say("_ink.example.com", &[]);
    pass(DAY);
    off.look(&handle("wren"), Duration::ZERO).await.unwrap();
    assert_eq!(asked(&off, APEX), StatusCode::NOT_FOUND, "a bare name whose record is gone is still served");
}

#[tokio::test(flavor = "multi_thread")]
async fn control_twin_of_bare_name_drops_with_bare_on() {
    let host = pointed();
    host.zone.point(WWW, "wren.uses.ink");
    host.add("wren", WWW);
    host.look("wren").await;
    host.zone.say("_ink.example.com", &[]);
    host.look("wren").await;
    assert_eq!(asked(&host.proof, APEX), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn lost_name_leaves_its_twin_held_and_counted() {
    let host = Host::with(|rules| rules.most = 2);
    for site in SITES {
        host.zone.address(site, &[OURS]);
    }
    host.zone.address(APEX, &[OURS]);
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    host.zone.point(WWW, "wren.uses.ink");
    host.add("wren", WWW);
    host.look("wren").await;
    host.zone.point(WWW, "robin.uses.ink");
    host.add("robin", WWW);
    assert_eq!(host.look("robin").await.0, Some(State::Live));
    assert_eq!(asked(&host.proof, APEX), StatusCode::NOT_FOUND, "the twin goes with its main");
    pass(31 * DAY);
    host.look("wren").await;
    assert_eq!(host.proof.fronts.held().unwrap(), 1, "only robin's name is held");
    host.zone.point(BLOG, "charlie.uses.ink");
    host.add("charlie", BLOG);
    assert_eq!(host.look("charlie").await.0, Some(State::Live), "one name served, room left");
}

#[tokio::test(flavor = "multi_thread")]
async fn txt_shapes_that_must_not_name_a_writer() {
    for text in ["wren.uses.ink robin.uses.ink", "wren.uses.ink.evil.example", "wren.other-ink.example"] {
        let host = pointed();
        host.zone.say("_ink.example.com", &[text]);
        host.add("wren", APEX);
        assert_eq!(host.look("wren").await.1, Some(Found::Unnamed), "{text}");
        assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND, "{text}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn txt_shapes_that_must_name_a_writer() {
    for text in ["WREN.USES.INK.", "  wren.uses.ink  "] {
        let host = pointed();
        host.zone.say("_ink.example.com", &[text]);
        host.add("wren", APEX);
        assert_eq!(host.look("wren").await.0, Some(State::Live), "{text:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn addresses_aaaa_only_and_silent_handle() {
    let host = pointed();
    host.zone.address(APEX, &[OURS6]);
    host.add("wren", APEX);
    assert_eq!(host.look("wren").await.0, Some(State::Live), "AAAA alone, as ours is");
    host.zone.address(APEX, &[OURS, "2001:db8::99"]);
    assert_eq!(host.look("wren").await.1, Some(Found::Strays(vec!["2001:db8::99".parse().unwrap()])));
    host.zone.address(APEX, &[OURS]);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    host.zone.address("wren.uses.ink", &[]);
    assert_eq!(host.look("wren").await, (Some(State::Live), None), "no address of ours says nothing");
    assert_eq!(host.asked(APEX), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn weekly_limit_covers_the_twin() {
    let host = Host::with(|rules| rules.weekly = 1);
    host.zone.address("wren.uses.ink", &[OURS]);
    host.zone.address(APEX, &[OURS]);
    host.zone.point(WWW, "wren.uses.ink");
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    host.add("wren", WWW);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND, "the twin is a new name too");
}

#[tokio::test(flavor = "multi_thread")]
async fn name_blocked_while_its_replacement_waits() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    host.add("wren", NOTES);
    host.proof.fronts.block(NOTES, clock()).unwrap();
    assert_eq!(host.look("wren").await, (Some(State::Taken), Some(Found::Blocked)));
    assert_eq!(host.asked(BLOG), StatusCode::OK, "the old name is kept");
}
