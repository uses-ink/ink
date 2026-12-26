//! What waits for the pace of a writer, and what does not.

use std::io::Write as _;
use std::num::NonZeroU32;
use std::process::{Child, Stdio};
use std::time::Duration;

use tempfile::TempDir;

use crate::lies::{lying, noted};
use crate::soon::soon;
use crate::town::Town;

/// One whose folders are built once a minute, by builds that always name another picture that waits. A stop waits longer.
fn slow() -> (Town, TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let town = Town::with(|host| {
        lying(temp.path(), host, "exit 0");
        host.share.pace = NonZeroU32::MIN;
        host.pace.stop = Duration::from_mins(5);
    });
    (town, temp)
}

fn send(town: &Town, name: &str) -> Child {
    let mut ssh = town.client("ssh", "wren");
    let mut ssh = ssh.args(["127.0.0.1", name]).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    ssh.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    ssh
}

/// Ends the server, once all it waits for is done.
fn stop(town: &mut Town) {
    town.stop.cancel();
    town.runtime.block_on(town.served.take().unwrap()).unwrap();
}

#[test]
fn what_builds_name_has_a_site_built_no_more_often_than_its_writer_may_and_a_stop_does_not_wait_for_it() {
    let (mut town, temp) = slow();
    let sent = send(&town, "hi.md");
    soon("nothing was shrunk", || noted(temp.path(), "ink.shrunk") == 1);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(noted(temp.path(), "ink.built"), 1, "the one build a minute was that of the upload");
    stop(&mut town);
    let said = sent.wait_with_output().unwrap();
    let said = String::from_utf8(said.stderr).unwrap();
    assert!(said.contains("the rest of your pictures come once this server is back"), "{said}");
    assert!(town.has("wren", "/hi/"));
    assert_eq!(noted(temp.path(), "ink.built"), 1);
}

#[test]
fn one_who_leaves_does_not_wait_for_the_pace_of_their_pictures() {
    let (town, temp) = slow();
    let sent = send(&town, "hi.md");
    soon("nothing was shrunk", || noted(temp.path(), "ink.shrunk") == 1);
    let left = town.ssh("wren", &["leave", "wren"], b"");
    assert!(left.ok() && left.out.contains("bye"), "{}{}", left.out, left.err);
    sent.wait_with_output().unwrap();
}

#[test]
fn what_was_sent_is_built_before_a_stop_though_it_is_too_soon() {
    let (mut town, temp) = slow();
    let sent = [send(&town, "one.md")];
    soon("nothing was shrunk", || noted(temp.path(), "ink.shrunk") == 1);
    let next = send(&town, "two.md");
    soon("it was not sent", || town.sent("wren").len() == 2);
    // It waits for its turn by then, or comes too late for this server.
    std::thread::sleep(Duration::from_millis(300));
    assert!(!town.has("wren", "/two/"));
    stop(&mut town);
    assert!(town.has("wren", "/two/"));
    for ssh in sent.into_iter().chain([next]) {
        ssh.wait_with_output().unwrap();
    }
}
