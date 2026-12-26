//! The DNS of a test, and the ink that asks it.

use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use futures_util::future::{BoxFuture, pending, ready};
use ink_server::{Dns, Fronts, Issue, Layout, Lost, Proof, Rules};
use model::Address;

/// A DNS of a test: the CNAME of each name.
#[derive(Debug, Clone, Default)]
pub struct Zone {
    pub cnames: Arc<Mutex<BTreeMap<String, String>>>,
    /// Whether the host takes bare names.
    pub bare: bool,
}

impl Zone {
    /// What to point a name at for its DNS to never answer.
    pub const NEVER: &str = "never";

    pub fn point(&self, name: &str, to: Option<&str>) {
        let mut records = self.cnames.lock().unwrap();
        match to {
            Some(to) => records.insert(name.to_owned(), to.to_owned()),
            None => records.remove(name),
        };
    }

    /// What proves domains against it, with no patience at all: one wrong look makes a name quiet.
    pub fn proof(self, layout: Layout, ink: Address) -> Proof {
        let day = std::time::Duration::from_hours(24);
        let rules = Rules {
            bare: self.bare,
            account: None,
            issuer: "letsencrypt.org".to_owned(),
            most: 100,
            weekly: 5,
            every: day,
            patience: std::time::Duration::ZERO,
            grace: day,
            wait: day,
        };
        let fronts = Fronts::new(layout).waiting(disk::Lock::within(std::time::Duration::from_millis(100)));
        Proof::new(fronts, ink, rules, Arc::new(self), || jiff::Timestamp::UNIX_EPOCH)
    }
}

impl Dns for Zone {
    fn cname<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        let found = self.cnames.lock().unwrap().get(name).cloned();
        match found.as_deref() {
            Some(Self::NEVER) => Box::pin(pending()),
            _ => Box::pin(ready(Ok(found))),
        }
    }

    /// Only ink's own names have one.
    fn addresses<'a>(&'a self, name: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>> {
        let ours = name.ends_with(".localhost").then(|| IpAddr::from([192, 0, 2, 1]));
        Box::pin(ready(Ok(ours.into_iter().collect())))
    }

    fn text<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Box::pin(ready(Ok(Vec::new())))
    }

    fn caa<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Box::pin(ready(Ok(None)))
    }
}
