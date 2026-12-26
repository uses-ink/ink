use std::os::unix::fs::PermissionsExt as _;
use std::sync::atomic::{AtomicBool, Ordering};

use camino::Utf8PathBuf;
use jiff::Timestamp;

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

/// Else a build that was taken over is asked for again at once, for ever, and the posts of all others wait behind it.
#[test]
fn a_build_that_names_a_day_that_is_past_is_not_believed() {
    let temp = tempfile::tempdir().unwrap();
    let program = Utf8PathBuf::from_path_buf(temp.path().join("bent")).unwrap();
    let ink = env!("CARGO_BIN_EXE_ink-server");
    let bent = format!("#!/bin/sh\n'{ink}' \"$@\" | sed -u 's/\"next\":null/\"next\":\"2020-01-01T00:00:00Z\"/'\n");
    std::fs::write(&program, bent).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let town = Town::with(|host| host.worker.program = program);
    let said = town.ssh("wren", &["day.md"], b"# Day\n");
    assert!(said.ok(), "{}", said.err);
    assert_eq!(town.ahead("wren"), None);
}
