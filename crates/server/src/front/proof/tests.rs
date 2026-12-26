mod ending;
mod refusing;
mod serving;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use camino::Utf8PathBuf;
use futures_util::future::{BoxFuture, ready};
use jiff::Timestamp;
use model::Handle;

use super::{Proof, Rules};
use crate::front::{Dns, Found, Fronts, Issue, Lost, State};
use crate::layout::Layout;

thread_local!(static NOW: Cell<i64> = const { Cell::new(1_000_000) });

fn clock() -> Timestamp {
    Timestamp::from_second(NOW.get()).unwrap()
}

fn pass(time: Duration) {
    NOW.set(NOW.get() + i64::try_from(time.as_secs()).unwrap());
}

const HOUR: Duration = Duration::from_hours(1);
const DAY: Duration = Duration::from_hours(24);

/// A DNS of a test.
#[derive(Debug, Default)]
struct Zone {
    cnames: Mutex<BTreeMap<String, String>>,
    addresses: Mutex<BTreeSet<String>>,
    caa: Mutex<BTreeMap<String, Vec<Issue>>>,
    down: Mutex<bool>,
}

impl Zone {
    fn point(&self, name: &str, to: &str) {
        self.cnames.lock().unwrap().insert(name.to_owned(), to.to_owned());
    }

    fn forget(&self, name: &str) {
        self.cnames.lock().unwrap().remove(name);
    }

    fn answer<'a, T: Send + 'a>(&self, value: T) -> BoxFuture<'a, Result<T, Lost>> {
        Box::pin(ready(if *self.down.lock().unwrap() { Err(Lost) } else { Ok(value) }))
    }
}

impl Dns for Arc<Zone> {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        self.answer(self.cnames.lock().unwrap().get(name).cloned())
    }

    fn addressed<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<bool, Lost>> {
        self.answer(self.addresses.lock().unwrap().contains(name))
    }

    fn caa<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        self.answer(self.caa.lock().unwrap().get(name).cloned())
    }
}

struct Host {
    _temp: tempfile::TempDir,
    layout: Layout,
    zone: Arc<Zone>,
    proof: Proof,
}

fn handle(name: &str) -> Handle {
    name.parse().unwrap()
}

impl Host {
    fn new() -> Self {
        Self::with(|_| {})
    }

    fn with(change: impl FnOnce(&mut Rules)) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
        let mut rules = Rules {
            account: Some("https://ca.example/acct/7".to_owned()),
            issuer: "letsencrypt.org".to_owned(),
            most: 10,
            weekly: 3,
            every: HOUR,
            patience: 3 * HOUR,
            grace: 30 * DAY,
        };
        change(&mut rules);
        let zone = Arc::new(Zone::default());
        let proof = Proof::new(
            Fronts::new(layout.clone()),
            "https://uses.ink".parse().unwrap(),
            rules,
            Arc::new(Arc::clone(&zone)),
            clock,
        );
        Self { _temp: temp, layout, zone, proof }
    }

    fn add(&self, who: &str, name: &str) {
        self.proof.add(&handle(who), name).unwrap();
    }

    async fn look(&self, who: &str) -> (Option<State>, Option<Found>) {
        self.proof.look(&handle(who)).await.unwrap();
        let tie = self.proof.fronts.book(&handle(who)).unwrap().tie;
        (tie.as_ref().map(|tie| tie.state), tie.and_then(|tie| tie.found))
    }

    /// What Caddy is told of a name.
    fn asked(&self, name: &str) -> StatusCode {
        self.proof.ask(&format!("domain={name}"))
    }

    fn served(&self, who: &str) -> Option<String> {
        self.proof.fronts.served(&handle(who)).unwrap().map(|name| name.to_string())
    }
}

const BLOG: &str = "blog.example.com";
