//! A host switches domains off: what was served is stopped by the start itself, which waits for no one to do so.

use std::io::{Read as _, Write as _};
use std::net::{IpAddr, TcpStream};
use std::sync::Arc;

use futures_util::future::{BoxFuture, ready};
use ink_server::{Dns, Fronts, Issue, Layout, Lost, Proof, Rules};

use crate::held::Held;
use crate::running::Running;
use crate::server;

/// A DNS where every name has all it takes to be wren's.
#[derive(Debug)]
struct Wrens;

impl Dns for Wrens {
    fn cname<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<String>, Lost>> {
        Box::pin(ready(Ok(None)))
    }

    fn addresses<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<IpAddr>, Lost>> {
        Box::pin(ready(Ok(vec![IpAddr::from([192, 0, 2, 1])])))
    }

    fn text<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Vec<String>, Lost>> {
        Box::pin(ready(Ok(vec!["wren.localhost".to_owned()])))
    }

    fn caa<'a>(&'a self, _: &'a str) -> BoxFuture<'a, Result<Option<Vec<Issue>>, Lost>> {
        Box::pin(ready(Ok(None)))
    }
}

/// A folder whose books have `example.com` served as wren's.
fn served() -> (tempfile::TempDir, Fronts) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("ink/layout"), r#"{"layout":1}"#).unwrap();
    let root = camino::Utf8PathBuf::from_path_buf(folder.path().join("ink")).unwrap();
    let layout = Layout::new(root);
    let day = std::time::Duration::from_hours(24);
    let rules = Rules {
        bare: true,
        account: None,
        issuer: "letsencrypt.org".to_owned(),
        most: 5,
        weekly: 5,
        every: day,
        patience: day,
        grace: day,
        wait: day,
    };
    let ink = "http://localhost".parse().unwrap();
    let fronts = Fronts::new(layout.clone());
    let proof = Proof::new(fronts.clone(), ink, rules, Arc::new(Wrens), || jiff::Timestamp::UNIX_EPOCH);
    let wren = "wren".parse().unwrap();
    proof.add(&wren, "example.com").unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_time().build().unwrap();
    runtime.block_on(proof.look(&wren, std::time::Duration::ZERO)).unwrap();
    assert!(fronts.served(&wren).unwrap().is_some());
    (folder, fronts)
}

#[test]
fn a_start_with_bare_or_all_domains_off_serves_no_bare_name() {
    // With domains on and bare off, the first look would stop it too in a moment; with them all off, nothing else does.
    for words in [&["--domains.listen=127.0.0.1:0", "--domains.bare=false"][..], &[]] {
        let (folder, fronts) = served();
        let mut running = Running::start(&folder, words);
        running.hear("switched off are served no more");
        let name = "example.com".parse().unwrap();
        assert_eq!(fronts.whose(&name).unwrap(), None, "{words:?}");
        let listed = String::from_utf8(server(&folder, &["domains"]).output().unwrap().stdout).unwrap();
        assert!(listed.contains("quiet") && listed.contains("switched off"), "{words:?}: {listed}");
        drop(running);
    }
}

fn lock(folder: &tempfile::TempDir) -> Held {
    Held::lock(folder.path().join("ink/domains.lock").to_str().unwrap())
}

#[test]
fn a_start_waits_for_no_one_who_holds_the_books() {
    for words in [&["--domains.listen=127.0.0.1:0", "--domains.bare=false"][..], &[]] {
        let (folder, fronts) = served();
        let other = lock(&folder);
        // Up and answering while the lock is held, and the books are put right once it is free.
        let mut running = Running::start(&folder, &[words, &["--domains.every=1s"]].concat());
        let mut web = TcpStream::connect(running.at("http")).unwrap();
        web.write_all(b"GET /.well-known/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
        let mut answer = String::new();
        web.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200"), "{words:?}: {answer}");
        drop(other);
        running.hear("switched off are served no more");
        assert_eq!(fronts.whose(&"example.com".parse().unwrap()).unwrap(), None, "{words:?}");
    }
}

/// Told to stop while what it does waits for the lock, a server ends all the same.
#[test]
fn a_stop_waits_for_no_one_who_holds_the_books() {
    let (folder, _) = served();
    let other = lock(&folder);
    let mut running = Running::start(&folder, &[]);
    running.stop();
    assert!(running.child.wait().unwrap().success());
    drop(other);
}
