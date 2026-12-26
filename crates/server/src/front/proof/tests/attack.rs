//! What an attack on domains found, kept as tests.

use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use axum::http::StatusCode;
use futures_util::future::{BoxFuture, ready};

use super::{BLOG, DAY, Host, clock, handle, pass};
use crate::front::{Dns, Found, Fronts, Issue, Lost, Proof, State};
use crate::writers::Writers;

async fn live(host: &Host) {
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    assert_eq!(host.look("wren").await.0, Some(State::Live));
}

fn encoded(name: &str) -> String {
    url::form_urlencoded::Serializer::new(String::new()).append_pair("domain", name).finish()
}

fn admitted(host: &Host) -> Writers {
    let writers = Writers::new(host.layout.clone());
    let key = russh::keys::PrivateKey::from(russh::keys::ssh_key::private::Ed25519Keypair::from_seed(&[7; 32]));
    let account = crate::keys::Account { handle: handle("wren"), key: key.public_key().clone() };
    host.layout.claim().map(drop).unwrap();
    writers.admit(&account).unwrap();
    writers
}

/// Another proof on the same files and zone, asking `dns`.
fn another(host: &Host, dns: Arc<dyn Dns>) -> Proof {
    let fronts = Fronts::new(host.layout.clone());
    Proof::new(fronts, "https://uses.ink".parse().unwrap(), host.proof.rules.clone(), dns, clock)
}

#[tokio::test(flavor = "multi_thread")]
async fn caddy_is_told_yes_only_of_the_name_itself() {
    let host = Host::new();
    live(&host).await;
    let soft = (1..=20).map(|n| format!("bl{}og.example.com", "\u{ad}".repeat(n)));
    let other = ["\u{ff42}log.example.com", "blog\u{3002}example.com", "bl\u{200b}og.example.com", "BLOG.example.com"];
    let other = other.into_iter().chain(["blog.example.com.", "http://blog.example.com"]).map(str::to_owned);
    let said: Vec<_> = soft.chain(other).filter(|name| host.proof.ask(&encoded(name)) == StatusCode::OK).collect();
    assert!(said.is_empty(), "spellings that get a yes: {said:?}");
    assert_eq!(host.proof.ask(&encoded(BLOG)), StatusCode::OK);
}

/// How often `act`, done while looks run without pause, is undone by one of them.
fn race(act: impl Fn(&Host, &Writers)) -> usize {
    const ROUNDS: usize = 100;
    let host = Host::new();
    let writers = admitted(&host);
    host.zone.point(BLOG, "wren.uses.ink");
    let runtime = || tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_time().build().unwrap();
    let mut undone = 0;
    for _ in 0..ROUNDS {
        writers.reopen(&handle("wren"), clock()).unwrap();
        host.add("wren", BLOG);
        runtime().block_on(host.look("wren"));
        let (stop, turns) = (AtomicBool::new(false), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let runtime = runtime();
                while !stop.load(Ordering::Relaxed) {
                    // One that fails for the files going away beside it is as good as one that did nothing.
                    drop(runtime.block_on(host.proof.look(&handle("wren"), Duration::ZERO)));
                    turns.fetch_add(1, Ordering::Relaxed);
                }
            });
            while turns.load(Ordering::Relaxed) < 2 {
                std::thread::yield_now();
            }
            act(&host, &writers);
            stop.store(true, Ordering::Relaxed);
        });
        undone += usize::from(host.asked(BLOG) == StatusCode::OK);
    }
    undone
}

#[test]
fn a_look_does_not_undo_what_the_host_removes() {
    assert_eq!(race(|host, _| drop(Fronts::new(host.layout.clone()).remove(BLOG, clock()).unwrap())), 0);
}

#[test]
fn a_look_does_not_give_a_closed_writer_their_name_back() {
    assert_eq!(
        race(|_, writers| {
            writers.close(&handle("wren")).unwrap();
        }),
        0
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_kept_of_a_closed_writer_is_dropped_by_the_next_look() {
    let host = Host::new();
    let writers = admitted(&host);
    live(&host).await;
    let book = host.proof.fronts.book(&handle("wren")).unwrap();
    writers.close(&handle("wren")).unwrap();
    host.proof.fronts.keep(&handle("wren"), &book).unwrap();
    host.proof.fronts.hold(&BLOG.parse().unwrap(), &handle("wren")).unwrap();
    pass(400 * DAY);
    assert_eq!(host.look("wren").await.0, None);
    assert_eq!(host.asked(BLOG), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_look_stops_a_name_whose_record_names_another_by_now() {
    let host = Host::new();
    live(&host).await;
    // Off for two months, or a backup from then.
    pass(60 * DAY);
    host.zone.point(BLOG, "robin.uses.ink");
    let again = another(&host, Arc::new(Arc::clone(&host.zone)));
    again.look(&handle("wren"), Duration::ZERO).await.unwrap();
    assert_eq!(again.ask(&encoded(BLOG)), StatusCode::NOT_FOUND);
}

/// A DNS that never answers, or one where every name leads a step on, and which counts what it is asked.
#[derive(Debug, Default)]
struct Hostile {
    silent: bool,
    asked: AtomicUsize,
}

impl Dns for Arc<Hostile> {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        if self.silent {
            return Box::pin(std::future::pending());
        }
        let hop: usize = name.split('.').next().and_then(|label| label.strip_prefix('h')?.parse().ok()).unwrap_or(0);
        let next = if hop == 7 { "wren.uses.ink".to_owned() } else { format!("h{}.example.com", hop + 1) };
        Box::pin(ready(Ok(Some(next))))
    }

    fn addresses<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>> {
        Box::pin(ready(Ok(Vec::new())))
    }

    fn text<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Box::pin(ready(Ok(Vec::new())))
    }

    fn caa<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        Box::pin(ready(Ok(None)))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn one_look_asks_a_bounded_number_of_questions() {
    let host = Host::new();
    let dns = Arc::new(Hostile::default());
    let proof = another(&host, Arc::new(Arc::clone(&dns)));
    proof.add(&handle("wren"), &format!("{}example.com", "a.".repeat(8))).unwrap();
    proof.look(&handle("wren"), Duration::ZERO).await.unwrap();
    let asked = dns.asked.load(Ordering::Relaxed);
    assert!(asked <= 20, "one look asked {asked} questions");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_at_a_zone_that_never_answers_ends_and_changes_nothing() {
    let host = Host::new();
    live(&host).await;
    let proof = another(&host, Arc::new(Arc::new(Hostile { silent: true, ..Hostile::default() })));
    proof.look(&handle("wren"), Duration::ZERO).await.unwrap();
    assert_eq!(proof.ask(&encoded(BLOG)), StatusCode::OK, "what was served still is");
    proof.add(&handle("robin"), "new.example.com").unwrap();
    proof.look(&handle("robin"), Duration::ZERO).await.unwrap();
    let tie = proof.fronts.book(&handle("robin")).unwrap().tie.unwrap();
    assert_eq!(tie.found, Some(Found::Silent));
}
