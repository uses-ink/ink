//! A build that was ready, and ended by itself.

use procfs::process::{Process, all_processes};
use rustix::process::{Pid, Signal, kill_process};

use crate::soon::soon;
use crate::town::Town;

/// All processes this one started and did not hear the end of.
fn children() -> Vec<Process> {
    let own = i32::try_from(std::process::id()).unwrap();
    let ours = |process: &Process| process.stat().is_ok_and(|stat| stat.ppid == own);
    all_processes().unwrap().flatten().filter(ours).collect()
}

#[test]
fn one_that_was_ready_and_ended_is_not_left_behind() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let ready = children();
    assert_eq!(ready.len(), 1, "one is ready for the next build");
    kill_process(Pid::from_raw(ready[0].pid).unwrap(), Signal::KILL).unwrap();
    soon("nobody heard that it ended", || children().is_empty());
    assert!(town.ssh("wren", &["hi.md"], b"Again.\n").ok());
    assert!(town.page("wren", "/hi/").contains("Again."));
}
