//! A full disk is run into by every writer who sends, so the log hears of it once a minute, for all of them.

use std::time::Duration;

use disk::Draft;

/// Says how many files were refused since the last time, when any were.
pub(super) fn told() {
    let files = Draft::turned_away();
    if files > 0 {
        tracing::error!(files, "the disk is at what it keeps free: nothing more is taken");
    }
}

/// Tells of them for as long as it is polled.
pub(super) async fn telling() {
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        told();
    }
}
