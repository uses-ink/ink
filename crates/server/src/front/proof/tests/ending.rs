use crate::front::Found;
use crate::front::State;
use crate::front::Turned;
use axum::http::StatusCode;

use super::{BLOG, DAY, HOUR, Host, clock, handle, pass};

#[tokio::test(flavor = "multi_thread")]
async fn a_name_that_stops_leading_here_goes_quiet_and_is_let_go_much_later() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    // A DNS that does not answer says nothing, however long.
    *host.zone.down.lock().unwrap() = true;
    pass(40 * DAY);
    assert_eq!(host.look("wren").await, (Some(State::Live), None));
    *host.zone.down.lock().unwrap() = false;
    host.zone.forget(BLOG);
    assert_eq!(host.look("wren").await.0, Some(State::Live), "not at once");
    pass(2 * HOUR);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    pass(2 * HOUR);
    assert_eq!(host.look("wren").await, (Some(State::Quiet), Some(Found::Nothing)));
    assert_eq!((host.served("wren"), host.asked(BLOG)), (None, StatusCode::NOT_FOUND));
    host.zone.point(BLOG, "wren.uses.ink");
    assert_eq!(host.look("wren").await, (Some(State::Live), None), "and comes back by itself");
    host.zone.forget(BLOG);
    host.look("wren").await;
    pass(4 * HOUR);
    assert_eq!(host.look("wren").await.0, Some(State::Quiet));
    pass(29 * DAY);
    assert_eq!(host.look("wren").await.0, Some(State::Quiet));
    pass(2 * DAY);
    assert_eq!(host.look("wren").await.0, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wish_that_is_never_proven_is_let_go() {
    let host = Host::new();
    host.add("wren", BLOG);
    pass(31 * DAY);
    assert_eq!(host.look("wren").await.0, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_block_stops_a_name_that_is_served() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    host.look("wren").await;
    assert_eq!(host.proof.fronts.block("example.com", clock()).unwrap(), [handle("wren")]);
    assert_eq!((host.served("wren"), host.asked(BLOG)), (None, StatusCode::NOT_FOUND));
    assert!(matches!(host.proof.add(&handle("wren"), BLOG), Err(Turned::Blocked(_))));
    assert!(host.proof.fronts.unblock("example.com").unwrap());
    host.add("wren", BLOG);
}
