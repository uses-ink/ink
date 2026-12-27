use std::num::NonZeroUsize;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use camino::Utf8PathBuf;
use jiff::Timestamp;

use crate::share::told;
use crate::soon::soon;
use crate::town::Town;

/// Whether it is Christmas by the clock below.
static DAY: AtomicBool = AtomicBool::new(false);

/// A clock that stands at a second before Christmas, until it is told to go on.
fn eve() -> Timestamp {
    let now = if DAY.load(Ordering::Relaxed) { "2026-12-25T00:00:00Z" } else { "2026-12-24T23:59:59Z" };
    now.parse().unwrap()
}

#[test]
fn a_post_dated_ahead_comes_by_itself_on_its_day() {
    let town = Town::with(|host| host.worker.clock = eve);
    let said = town.ssh("wren", &["2026-12-25-day.md"], b"# Day\n");
    assert!(said.ok() && said.err.contains("waits for 2026-12-25"), "{}", said.err);
    assert!(!town.has("wren", "/day/"));
    DAY.store(true, Ordering::Relaxed);
    soon("it did not come", || town.has("wren", "/day/"));
    // The next one is told of too, and none is kept once it is gone.
    let said = town.ssh("wren", &["2027-02-01-plan.md"], b"# Plan\n");
    // Nobody heard the build that put the day up, so this one tells of it.
    assert!(said.ok() && said.err.contains("2026-12-25-day.md"), "{}", said.err);
    assert_eq!(town.ahead("wren").as_deref(), Some("\"2027-02-01T00:00:00Z\""));
    town.sftp("wren", "rm 2027-02-01-plan.md\n");
    assert_eq!(town.ahead("wren"), None);
}

/// A server with one turn or more whose builds do `what` first, and the file they do it to, once the day has come of a post
/// that each of these waits for.
fn all_due(turns: usize, what: &str, who: &[String]) -> (Town, tempfile::TempDir, std::path::PathBuf) {
    let mut kept = None;
    let town = Town::with(|host| {
        (host.share.builds, host.share.ready) = (NonZeroUsize::new(turns).unwrap(), Duration::ZERO);
        (host.worker.time, host.worker.clock) = (Duration::from_mins(1), eve);
        kept = Some(told(host, &format!("[ ! -e \"$0.day\" ] || {{ {what}; }}"), ":"));
    });
    for who in who {
        town.admit(who, who);
        assert!(town.ssh(who, &["2026-12-25-day.md"], b"# Day\n").ok());
    }
    let (temp, said) = kept.unwrap();
    std::fs::write(temp.path().join("ink.day"), "").unwrap();
    DAY.store(true, Ordering::Relaxed);
    (town, temp, said)
}

#[test]
fn a_post_that_is_due_does_not_wait_for_one_of_another_that_hangs() {
    let who = ["finch", "robin", "swift"].map(str::to_owned);
    // The first of them, by its name. One turn is kept for those who send something, and another is left.
    let (town, _temp, _said) = all_due(3, "case \"$*\" in *finch*) exec sleep 9;; esac", &who);
    soon("they wait for another", || town.has("robin", "/day/") && town.has("swift", "/day/"));
    assert!(!town.has("finch", "/day/"));
}

#[test]
fn however_many_that_are_due_hang_one_turn_is_kept_for_who_sends_something() {
    let who = ["finch", "robin", "swift"].map(str::to_owned);
    let hangs = "case \"$*\" in */wren/*) ;; *) echo x; cat > /dev/null; exit 1;; esac";
    let (town, _temp, said) = all_due(2, hangs, &who);
    let hung = || std::fs::read_to_string(&said).unwrap().lines().count();
    soon("none is built", || hung() > 0);
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    assert_eq!(hung(), 1, "more had a turn");
}

#[test]
fn whoever_sends_something_is_not_behind_all_posts_that_are_due() {
    let who: Vec<_> = (0..8).map(|n| format!("robin{n}")).collect();
    // None is over before wren's text is there, however slow the machine is.
    let hold = "echo \"$*\"; while [ ! -e \"$0.sent\" ]; do sleep 0.02; done; sleep 0.1";
    let (town, temp, said) = all_due(1, hold, &who);
    let built = || std::fs::read_to_string(&said).unwrap();
    soon("none is built", || !built().is_empty());
    std::thread::scope(|scope| {
        let sent = scope.spawn(|| town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
        soon("it did not arrive", || town.holds("wren", "hi.md"));
        std::fs::write(temp.path().join("ink.sent"), "").unwrap();
        assert!(sent.join().unwrap());
    });
    soon("some did not come", || who.iter().all(|who| town.has(who, "/day/")));
    let order = built();
    assert!(!order.lines().last().unwrap().contains("wren"), "all others came first: {order}");
}

/// A server whose builds say that the next post is due then. The folder holds the program that does.
fn bent(next: &str, clock: fn() -> Timestamp) -> (Town, tempfile::TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let program = Utf8PathBuf::from_path_buf(temp.path().join("bent")).unwrap();
    let ink = env!("CARGO_BIN_EXE_ink-server");
    let bent = format!("#!/bin/sh\n'{ink}' \"$@\" | sed -u 's/\"next\":null/\"next\":\"{next}\"/'\n");
    std::fs::write(&program, bent).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let town = Town::with(|host| (host.worker.program, host.worker.clock) = (program, clock));
    let said = town.ssh("wren", &["day.md"], b"# Day\n");
    assert!(said.ok(), "{}", said.err);
    (town, temp)
}

/// Else a build that was taken over is asked for again at once, for ever, and the posts of all others wait behind it.
#[test]
fn a_build_that_names_a_day_that_is_past_is_not_believed() {
    let (town, _program) = bent("2020-01-01T00:00:00Z", || Timestamp::MAX);
    assert_eq!(town.ahead("wren"), None);
}

/// Else one that always names the next second has its site built every second.
#[test]
fn a_build_that_names_a_moment_waits_for_the_next_quarter_of_an_hour() {
    let (town, _program) = bent("2026-12-24T18:15:01Z", || "2026-12-24T18:15:00Z".parse().unwrap());
    assert_eq!(town.ahead("wren").as_deref(), Some("\"2026-12-24T18:30:00Z\""));
    // Where a day begins at a quarter to: it is not late there.
    let (town, _program) = bent("2026-12-24T18:15:00Z", || "2026-12-24T18:14:59Z".parse().unwrap());
    assert_eq!(town.ahead("wren").as_deref(), Some("\"2026-12-24T18:15:00Z\""));
}
