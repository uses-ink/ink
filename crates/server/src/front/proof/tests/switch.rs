//! What a host switches off is served no more from then on, and is proven anew once switched on.

use std::time::Duration;

use axum::http::StatusCode;
use model::Front;

use super::{BLOG, DAY, Host, clock, handle, pass};
use crate::front::{Found, State};

const APEX: &str = "example.com";
const WWW: &str = "www.example.com";
const OURS: &str = "192.0.2.1";

/// wren served at `main`, with the other of the pair sent there.
async fn paired(main: &str) -> Host {
    let host = Host::new();
    host.zone.address("wren.uses.ink", &[OURS]);
    host.zone.address(APEX, &[OURS]);
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    host.zone.point(WWW, "wren.uses.ink");
    host.add("wren", main);
    host.look("wren").await;
    assert_eq!((host.asked(APEX), host.asked(WWW)), (StatusCode::OK, StatusCode::OK));
    host
}

#[tokio::test(flavor = "multi_thread")]
async fn bare_switched_off_serves_no_bare_name_at_once_and_the_rest_stays() {
    for (main, www) in [(APEX, StatusCode::NOT_FOUND), (WWW, StatusCode::OK)] {
        let host = paired(main).await;
        host.proof.fronts.rest(Front::bare, true, clock()).unwrap();
        assert_eq!((host.asked(APEX), host.asked(WWW)), (StatusCode::NOT_FOUND, www), "{main}");
        assert_eq!(host.proof.fronts.held().unwrap(), usize::from(main == WWW), "{main}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_switched_off_is_kept_however_long_and_proven_anew() {
    let host = paired(APEX).await;
    host.proof.fronts.rest(|_| true, true, clock()).unwrap();
    assert_eq!(host.asked(WWW), StatusCode::NOT_FOUND);
    pass(400 * DAY);
    host.proof.fronts.rest(|_| true, true, clock()).unwrap();
    let tie = host.proof.fronts.book(&handle("wren")).unwrap().tie.unwrap();
    assert_eq!((tie.state, tie.found), (State::Quiet, Some(Found::Off)));
    assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND, "switched on, it waits for a look");
    host.zone.say("_ink.example.com", &[]);
    assert_eq!(host.look("wren").await.0, Some(State::Quiet), "and has its grace again");
    assert_eq!(host.asked(APEX), StatusCode::NOT_FOUND);
    host.zone.say("_ink.example.com", &["wren.uses.ink"]);
    assert_eq!(host.look("wren").await, (Some(State::Live), None));
    assert_eq!(host.asked(APEX), StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_with_bare_off_stops_a_bare_name_with_no_patience() {
    let host = paired(APEX).await;
    let mut rules = host.proof.rules.clone();
    rules.bare = false;
    let off = host.beside(rules);
    off.look(&handle("wren"), Duration::ZERO).await.unwrap();
    let tie = off.fronts.book(&handle("wren")).unwrap().tie.unwrap();
    assert_eq!((tie.state, tie.found), (State::Quiet, Some(Found::Off)));
    assert_eq!(off.ask(&format!("domain={APEX}")), StatusCode::NOT_FOUND);
    assert_eq!(off.ask(&format!("domain={BLOG}")), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bare_name_still_on_the_books_is_refused_by_the_rules_alone() {
    let host = paired(APEX).await;
    let mut rules = host.proof.rules.clone();
    rules.bare = false;
    let off = host.beside(rules);
    assert_eq!(off.ask(&format!("domain={APEX}")), StatusCode::NOT_FOUND);
    assert_eq!(off.served(&handle("wren")), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_the_host_refuses_is_not_said_to_come_before_its_first_look() {
    let host = paired(APEX).await;
    let mut rules = host.proof.rules.clone();
    rules.bare = false;
    let off = host.beside(rules);
    let (apex, www) = (APEX.parse().unwrap(), WWW.parse().unwrap());
    off.doubt().unwrap();
    assert_eq!((off.unseen(&apex).unwrap(), off.unseen(&www).unwrap()), (None, Some(handle("wren"))));
    host.proof.doubt().unwrap();
    assert_eq!(host.proof.unseen(&apex).unwrap(), Some(handle("wren")));
    std::fs::create_dir_all(host.layout.blocked()).unwrap();
    std::fs::write(host.layout.blocked().join(APEX), "null").unwrap();
    assert_eq!(host.proof.unseen(&apex).unwrap(), None);
}

#[test]
fn books_that_cannot_be_read_are_not_taken_for_no_domains() {
    let host = Host::new();
    host.add("wren", "blog.example.com");
    std::fs::write(host.layout.book(&handle("wren")), "not JSON").unwrap();
    assert_eq!(host.proof.doubt().unwrap(), [handle("wren")], "one that cannot be read is doubted");
    std::fs::remove_dir_all(host.layout.writers()).unwrap();
    std::fs::write(host.layout.writers(), "").unwrap();
    assert!(host.proof.doubt().is_err());
}
