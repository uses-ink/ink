use std::time::Duration;

use tokio::time::Instant;

/// Waits for what a server does unseen, and fails with `never` when it does not come. It sleeps between two looks: one that
/// looked all the time would keep the server from the core it needs. What it waits for has to stay once it is there.
#[track_caller]
pub fn soon(never: &str, done: impl Fn() -> bool) {
    within(Duration::from_secs(4), never, done);
}

#[track_caller]
fn within(limit: Duration, never: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < limit, "{never}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[should_panic(expected = "it did not come")]
fn what_never_comes_fails() {
    within(Duration::from_millis(20), "it did not come", || false);
}
