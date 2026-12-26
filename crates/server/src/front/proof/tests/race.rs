//! A look that read the DNS before something changed, and settles after that did: what it read is dropped.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::http::StatusCode;
use futures_util::future::BoxFuture;
use model::{Front, Handle};
use tokio::sync::Notify;

use super::attack::admitted;
use super::{Host, Zone, clock, handle};
use crate::front::{Dns, Fronts, Issue, Lost, Proof, Rules};
use crate::writers::Gone;

const NAME: &str = "blog.example.com";

/// Answers the first CNAME asked of [`NAME`] with what the zone said then, and waits before it answers.
#[derive(Debug)]
struct Gate {
    zone: Arc<Zone>,
    armed: AtomicBool,
    reached: Notify,
    release: Notify,
}

impl Dns for Gate {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        Box::pin(async move {
            let said = self.zone.cnames.lock().unwrap().get(name).cloned();
            if name == NAME && self.armed.swap(false, Ordering::SeqCst) {
                self.reached.notify_one();
                self.release.notified().await;
            }
            Ok(said)
        })
    }

    fn addresses<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<std::net::IpAddr>, Lost>> {
        Dns::addresses(&self.zone, name)
    }

    fn text<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Dns::text(&self.zone, name)
    }

    fn caa<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Dns::caa(&self.zone, name)
    }
}

/// wren's look reads the DNS, `meanwhile` happens, and only then does the look settle.
async fn overtaken(host: &Host, meanwhile: impl AsyncFnOnce()) {
    // The look that is held back must not give its DNS up meanwhile.
    let rules = Rules { wait: Duration::from_secs(5), ..host.proof.rules.clone() };
    let gate = Arc::new(Gate {
        zone: Arc::clone(&host.zone),
        armed: AtomicBool::new(true),
        reached: Notify::new(),
        release: Notify::new(),
    });
    let ink = "https://uses.ink".parse().unwrap();
    let gated = Proof::new(Fronts::new(host.layout.clone()), ink, rules, gate.clone(), clock);
    let wren = handle("wren");
    let held_back = async { gated.look(&wren, Duration::ZERO).await.unwrap() };
    let overtaking = async {
        gate.reached.notified().await;
        meanwhile().await;
        gate.release.notify_one();
    };
    tokio::join!(held_back, overtaking);
}

fn holder(host: &Host) -> Option<Handle> {
    host.proof.fronts.holder(&NAME.parse::<Front>().unwrap()).unwrap()
}

/// wren and robin both ask for the name, whose record names wren.
fn wished() -> Host {
    let host = Host::new();
    host.zone.point(NAME, "wren.uses.ink");
    host.add("wren", NAME);
    host.add("robin", NAME);
    host
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_overtaken_by_another_writers_look_does_not_take_the_name_back() {
    let host = wished();
    host.look("wren").await;
    assert_eq!(host.served("wren").as_deref(), Some(NAME));
    overtaken(&host, async || {
        host.zone.point(NAME, "robin.uses.ink");
        host.look("robin").await;
    })
    .await;
    assert_eq!(holder(&host), Some(handle("robin")));
}

/// Nobody had the name, so what is kept of wren's is as it was: only who holds the name says it moved on.
#[tokio::test(flavor = "multi_thread")]
async fn a_name_that_went_to_another_while_it_was_read_stays_theirs() {
    let host = wished();
    overtaken(&host, async || {
        host.zone.point(NAME, "robin.uses.ink");
        host.look("robin").await;
    })
    .await;
    assert_eq!(holder(&host), Some(handle("robin")));
}

/// Nobody holds it before or after: only what is kept of wren's says that a later look found the record gone.
#[tokio::test(flavor = "multi_thread")]
async fn a_later_look_of_the_same_writer_is_not_undone_by_an_earlier_one() {
    let host = wished();
    overtaken(&host, async || {
        host.zone.forget(NAME);
        host.look("wren").await;
    })
    .await;
    assert_eq!((holder(&host), host.served("wren")), (None, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_does_not_undo_what_the_host_removes() {
    let host = wished();
    host.look("wren").await;
    overtaken(&host, async || drop(host.proof.fronts.remove(NAME, clock()).unwrap())).await;
    assert_eq!((holder(&host), host.asked(NAME)), (None, StatusCode::NOT_FOUND));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_does_not_give_a_closed_writer_their_name_back() {
    let host = Host::new();
    let writers = admitted(&host);
    host.zone.point(NAME, "wren.uses.ink");
    host.add("wren", NAME);
    host.look("wren").await;
    assert_eq!(host.asked(NAME), StatusCode::OK);
    overtaken(&host, async || assert_eq!(writers.close(&handle("wren")).unwrap(), Gone::Closed)).await;
    assert_eq!((holder(&host), host.asked(NAME)), (None, StatusCode::NOT_FOUND));
}

#[tokio::test(flavor = "multi_thread")]
async fn control_a_look_after_the_record_moved_leaves_the_name_with_robin() {
    let host = wished();
    host.look("wren").await;
    host.zone.point(NAME, "robin.uses.ink");
    host.look("robin").await;
    host.look("wren").await;
    assert_eq!(holder(&host), Some(handle("robin")));
}
