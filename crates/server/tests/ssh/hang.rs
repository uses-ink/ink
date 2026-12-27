//! A build that never ends costs its writer, and nobody else.

use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpStream};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpListener;

use crate::share::told;
use crate::soon::soon;
use crate::town::Town;

/// A server with `turns`, whose builds may take `time`, where those of each writer who is [marked](hang) never end.
fn town(turns: usize, time: Duration, who: &[&str]) -> (Town, tempfile::TempDir) {
    let mut kept = None;
    let town = Town::with(|host| {
        (host.share.builds, host.share.ready) = (NonZeroUsize::new(turns).unwrap(), Duration::ZERO);
        host.worker.time = time;
        // Whose folder it is stands in its words. One that hangs ends when it is told to, or each would take a second more.
        let hangs = "for one in \"$0\".hangs.*; do case \"$*\" in *\"/${one##*.}/\"*) echo \"${one##*.}\"; cat > /dev/null; exit 1;; esac; done";
        kept = Some(told(host, hangs, ":"));
    });
    for who in who {
        town.admit(who, who);
        assert!(town.ssh(who, &["hi.md"], b"Hi.\n").ok());
        soon("it is not safe on the disk", || !town.due(who));
    }
    (town, kept.unwrap().0)
}

fn mark(temp: &tempfile::TempDir, who: &str) -> PathBuf {
    temp.path().join(format!("ink.hangs.{who}"))
}

/// From now on the builds of this one never end.
fn hang(temp: &tempfile::TempDir, who: &str) {
    std::fs::write(mark(temp, who), "").unwrap();
}

/// How many builds hung so far.
fn hung(temp: &tempfile::TempDir) -> usize {
    // It is written once a build starts.
    std::fs::read_to_string(temp.path().join("said")).unwrap_or_default().lines().count()
}

fn site(town: &Town, who: &str) -> PathBuf {
    town.layout.site(&who.parse().unwrap()).into()
}

#[test]
fn a_start_builds_the_others_while_one_hangs_and_takes_what_is_sent() {
    let (town, temp) = town(3, Duration::from_mins(1), &["finch", "robin", "swift"]);
    // The first of them, by its name.
    hang(&temp, "finch");
    for who in ["finch", "robin", "swift"] {
        std::fs::remove_dir_all(site(&town, who)).unwrap();
    }
    let _runtime = town.runtime.enter();
    town.press.resume();
    soon("they wait for another", || town.has("robin", "/hi/") && town.has("swift", "/hi/"));
    assert!(town.site("finch").is_none() && hung(&temp) == 1);
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
}

#[test]
fn however_many_hang_that_nobody_waits_for_one_who_sends_something_does_not_wait() {
    let (town, temp) = town(2, Duration::from_mins(1), &["finch", "robin"]);
    for who in ["finch", "robin"] {
        hang(&temp, who);
        std::fs::remove_dir_all(site(&town, who)).unwrap();
    }
    let _runtime = town.runtime.enter();
    town.press.resume();
    soon("none hangs", || hung(&temp) > 0);
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert_eq!(hung(&temp), 1, "both had a turn");
}

#[test]
fn those_whose_builds_took_all_their_time_leave_a_turn_to_the_others_until_one_does_not() {
    let (town, temp) = town(2, Duration::from_secs(1), &[]);
    let send = |who: &str| town.ssh(who, &["hi.md"], format!("Hi {}.\n", hung(&temp)).as_bytes());
    let at_once = |then: &dyn Fn()| {
        std::thread::scope(|scope| {
            let both = ["finch", "robin"].map(|who| scope.spawn(move || send(who)));
            then();
            both.map(|one| one.join().unwrap())
        })
    };
    for who in ["finch", "robin"] {
        town.admit(who, who);
        hang(&temp, who);
    }
    for sent in at_once(&|| ()) {
        assert!(sent.err.contains("took more than"), "{}", sent.err);
    }
    let before = hung(&temp);
    let again = at_once(&|| {
        soon("none hangs", || hung(&temp) > before);
        assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
        assert_eq!(hung(&temp), before + 1, "both had a turn");
    });
    assert!(again.iter().all(|sent| !sent.ok()));
    std::fs::remove_file(mark(&temp, "finch")).unwrap();
    assert!(send("finch").ok());
}

#[test]
fn a_build_that_says_nothing_more_and_does_not_end_took_too_long() {
    let mut kept = None;
    let town = Town::with(|host| {
        host.worker.time = Duration::from_millis(300);
        // What it says goes elsewhere from then on, so it has closed what is listened to.
        kept = Some(told(host, "exec sleep 9", ":"));
    });
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.err.contains("took more than"), "{}", sent.err);
}

/// What the web says of `/hi/` of a writer.
fn read(at: SocketAddr, who: &str) -> String {
    let mut web = TcpStream::connect(at).unwrap();
    write!(web, "GET /hi/ HTTP/1.1\r\nHost: {who}.localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut said = String::new();
    web.read_to_string(&mut said).unwrap();
    said
}

fn spoil(site: &Path) {
    let pack = std::fs::File::options().write(true).open(site.join("pack")).unwrap();
    std::os::unix::fs::FileExt::write_all_at(&pack, &[0xff; 96], 0).unwrap();
}

#[test]
fn a_broken_site_is_built_again_while_the_build_of_another_hangs() {
    let (town, temp) = town(3, Duration::from_mins(1), &["finch", "robin"]);
    let hall = ink_server::Hall {
        connections: 9,
        silence: Duration::from_secs(9),
        proxy: None,
        parting: Duration::from_secs(1),
    };
    let listener = town.runtime.block_on(TcpListener::bind("127.0.0.1:0")).unwrap();
    let at = listener.local_addr().unwrap();
    town.runtime.spawn(Arc::clone(&town.web).serve(listener, hall, std::future::pending()));
    hang(&temp, "finch");
    for who in ["finch", "robin"] {
        spoil(&site(&town, who));
    }
    assert!(read(at, "finch").starts_with("HTTP/1.1 503"));
    soon("it is not built again", || hung(&temp) == 1);
    assert!(read(at, "robin").starts_with("HTTP/1.1 503"));
    soon("it waits for the other", || read(at, "robin").starts_with("HTTP/1.1 200"));
    // However often it is asked for meanwhile.
    assert!(read(at, "finch").starts_with("HTTP/1.1 503"));
    assert_eq!(hung(&temp), 1);
}
