use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, ExitStatus};

use camino::Utf8Path;
use rustix::process::Signal;

/// Where a process that is to be killed is told the folder, and what it is to do in it.
pub const ROOT: &str = "INK_TEST_KILLED_ROOT";
pub const WORK: &str = "INK_TEST_KILLED_WORK";

/// Every call that changes a folder or waits for the disk; not all are on every machine.
const CALLS: &str = "?rename,?renameat,?unlink,?unlinkat,?rmdir,?mkdir,?mkdirat,?link,?linkat,?write,?pwrite64,\
                     ?writev,?copy_file_range,?ftruncate,?fsync,?fdatasync,?utimensat";
/// The call that swaps two folders in one step.
const SWAP: &str = "?renameat2";
/// What `strace` writes for a call of a thread that ended before it could be asked which one it was.
const LOST: &str = "???";

/// Does `work` in a folder, seen by `strace`, which writes what it saw to `seen`; killed at the `nth` time it calls `call`, if
/// that is given. Without `swaps` it is as where two folders cannot be swapped.
pub fn child(root: &Utf8Path, work: &str, seen: &Utf8Path, swaps: bool, at: Option<(&str, usize)>) -> ExitStatus {
    let mut strace = Command::new("strace");
    strace.args(["-f", "-qq", "-o", seen.as_str(), "-e", &format!("trace={CALLS},{SWAP}")]);
    if !swaps {
        strace.args(["-e", &format!("inject={SWAP}:error=EINVAL")]);
    }
    if let Some((call, nth)) = at {
        strace.args(["-e", &format!("inject={call}:signal=KILL:when={nth}")]);
    }
    strace.arg(std::env::current_exe().unwrap());
    // On one thread, as the calls of each are counted by themselves.
    strace.args(["--exact", "layout::killed::the_one_that_is_killed", "--test-threads=1"]);
    let ended = strace.env(ROOT, root).env(WORK, work).output().expect("this test needs strace");
    let killed = at.is_some() && ended.status.signal() == Some(Signal::KILL.as_raw());
    assert!(killed || ended.status.success(), "{work}, {at:?}: {ended:?}");
    ended.status
}

/// Every call that was seen, and which of its kind it is: `strace` counts each kind by itself.
pub fn points(seen: &str, swaps: bool) -> Vec<(&str, usize)> {
    let mut counts = BTreeMap::new();
    let mut points = Vec::new();
    for line in seen.lines() {
        let Some((call, rest)) = line.split_whitespace().nth(1).and_then(|call| call.split_once('(')) else { continue };
        if call == LOST {
            continue;
        }
        let nth = counts.entry(call).and_modify(|nth| *nth += 1).or_insert(1);
        // What the test itself says changes no folder.
        let said = call == "write" && rest.starts_with("1,");
        if !said && (swaps || call != SWAP.trim_start_matches('?')) {
            points.push((call, *nth));
        }
    }
    points
}

#[test]
fn a_call_strace_could_not_name_is_no_point_to_kill_at() {
    let seen = "7 mkdir(\"a\", 0777) = 0\n8 ???( <unfinished ...>\n7 mkdir(\"b\", 0777) = 0\n";
    assert_eq!(points(seen, true), [("mkdir", 1), ("mkdir", 2)]);
}
