//! What a host keeps builds to, and that one writer's wait is no other's.

use std::num::{NonZeroU32, NonZeroUsize};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::time::Duration;

use russh::ChannelMsg;

use crate::blog::{push, taken, within};
use crate::caller::{wren, writer};
use crate::host::Host;
use crate::soon::soon;
use crate::town::Town;

/// Puts a script in the place of `ink` that writes to a file what `before` and `after` say around it.
pub fn told(host: &mut Host, before: &str, after: &str) -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let (script, said) = (temp.path().join("ink"), temp.path().join("said"));
    let (ink, to) = (&host.worker.program, said.display());
    let text = format!(
        "#!/bin/sh\n{{ {before}; }} >> '{to}'\n'{ink}' \"$@\"\ncode=$?\n{{ {after}; }} >> '{to}'\nexit $code\n"
    );
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    host.worker.program = script.to_str().unwrap().into();
    (temp, said)
}

#[test]
fn what_reads_a_folder_or_a_push_is_confined_and_told_nothing_of_the_server() {
    let mut kept = None;
    let town = within(Town::with(|host| kept = Some(told(host, "echo \"ran $*\"; env", ":"))), &[("hi.md", "Hi.\n")]);
    taken(&push(&town, &["main"]));
    let said = std::fs::read_to_string(kept.unwrap().1).unwrap();
    let (runs, names): (Vec<_>, Vec<_>) = said.lines().partition(|line| line.starts_with("ran "));
    for command in ["ran unpack ", "ran press "] {
        assert!(runs.iter().any(|run| run.starts_with(command)), "{command}: {said}");
    }
    assert!(runs.iter().all(|run| run.split(' ').any(|word| word == "--confine=full")), "{said}");
    // The last three are the shell's own.
    let known = ["RAYON_NUM_THREADS=", "PWD=", "SHLVL=", "_="];
    let more = names.iter().filter(|name| !known.iter().any(|known| name.starts_with(known)));
    assert_eq!(more.count(), 0, "{said}");
}

#[test]
fn a_build_stays_ready_for_the_next_of_the_same_writer_and_one_that_is_gone_is_no_loss() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(told(host, "echo in", "echo out")));
    let said = kept.unwrap();
    let so_far = || std::fs::read_to_string(&said.1).unwrap();
    for (text, page) in [("One.\n", "One."), ("Two.\n", "Two.")] {
        assert!(town.ssh("wren", &["hi.md"], text.as_bytes()).ok());
        assert!(town.page("wren", "/hi/").contains(page));
    }
    assert_eq!(so_far(), "in\n");
    // Its site is no longer the one it wrote, as when the host puts back a backup: it is of no more use, and says so.
    std::fs::remove_dir_all(town.layout.site(&"wren".parse().unwrap())).unwrap();
    assert!(town.ssh("wren", &["hi.md"], b"Two.\n").ok());
    assert!(town.page("wren", "/hi/").contains("Two."));
    // It has ended before another begins, which does a single build. That one has answered, and nobody waits for its end: it
    // may be at it still, or was made to before it could say so.
    assert!(["in\nout\nin\n", "in\nout\nin\nout\n"].contains(&so_far().as_str()), "{}", so_far());
}

#[test]
fn a_host_may_keep_none_ready() {
    let change: [fn(&mut Host); 2] = [|host| host.share.ready = Duration::ZERO, |host| host.worker.remember = 1];
    for change in change {
        let mut kept = None;
        let town = Town::with(|host| {
            change(host);
            kept = Some(told(host, "echo in", "echo out"));
        });
        for name in ["one.md", "two.md"] {
            assert!(town.ssh("wren", &[name], b"Hi there.\n").ok());
        }
        assert_eq!(std::fs::read_to_string(kept.unwrap().1).unwrap().matches("in\n").count(), 2);
    }
}

#[test]
fn one_that_is_of_no_use_for_a_while_ends() {
    let mut kept = None;
    let town = Town::with(|host| {
        host.share.ready = Duration::from_millis(50);
        kept = Some(told(host, "echo in", "echo out"));
    });
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let said = kept.unwrap();
    soon("it is there still", || std::fs::read_to_string(&said.1).unwrap() == "in\nout\n");
}

#[test]
fn no_more_are_built_at_once_than_the_host_says() {
    let mut kept = None;
    let town = Town::with(|host| {
        (host.share.builds, host.share.ready) = (NonZeroUsize::MIN, Duration::ZERO);
        kept = Some(told(host, "echo in; sleep 0.1", "echo out"));
    });
    town.admit("robin", "robin");
    std::thread::scope(|scope| {
        for who in ["wren", "robin"] {
            let town = &town;
            scope.spawn(move || assert!(town.ssh(who, &["hi.md"], b"Hi.\n").ok()));
        }
    });
    let said = std::fs::read_to_string(kept.unwrap().1).unwrap();
    assert!(said.starts_with("in\nout\nin\n"), "{said}");
}

/// What two builds say, each for a writer of its own, where all may take so much `memory`.
fn beside(memory: u64) -> String {
    let mut kept = None;
    let town = Town::with(|host| {
        (host.share.memory, host.worker.memory) = (memory, 60 << 20);
        // It holds 50 MB, all it was lent, or it would give most of that back: a text that is doubled until it is so long.
        let held = "held=aaaaaa; while [ ${#held} -lt 50000000 ]; do held=$held$held; done";
        kept = Some(told(host, &format!("echo in; {held}"), "echo out"));
    });
    town.admit("robin", "robin");
    for who in ["wren", "robin"] {
        assert!(town.ssh(who, &["hi.md"], b"Hi.\n").ok());
    }
    std::fs::read_to_string(kept.unwrap().1).unwrap()
}

#[test]
fn one_that_is_ready_gives_way_to_who_needs_its_memory() {
    assert_eq!(beside(90 << 20), "in\nout\nin\n");
}

#[test]
fn one_that_is_ready_stays_where_there_is_memory_for_both() {
    assert_eq!(beside(1 << 30), "in\nin\n");
}

#[test]
fn whoever_sends_without_end_waits_and_holds_up_nobody() {
    let town = Town::with(|host| {
        host.share.pace = NonZeroU32::MIN;
        host.share.builds = NonZeroUsize::MIN;
    });
    town.admit("robin", "robin");
    assert!(town.ssh("wren", &["one.md"], b"One.\n").ok());
    town.runtime.block_on(async {
        let caller = wren(&town).await;
        let mut second = caller.channel_open_session().await.unwrap();
        second.exec(true, "two.md").await.unwrap();
        second.data_bytes(&b"Two.\n"[..]).await.unwrap();
        second.eof().await.unwrap();
        let built = async { while !matches!(second.wait().await, None | Some(ChannelMsg::Close)) {} };
        assert!(tokio::time::timeout(Duration::from_millis(600), built).await.is_err(), "built at once");
        tokio::task::block_in_place(|| assert!(town.ssh("robin", &["hi.md"], b"Hi.\n").ok()));
    });
    assert!(town.has("wren", "/one/") && !town.has("wren", "/two/"));
    assert!(town.has("robin", "/hi/"));
}

#[test]
fn a_push_that_never_ends_holds_up_no_other() {
    let town = within(
        Town::with(|host| {
            host.share.builds = NonZeroUsize::MIN;
            host.worker.time = Duration::from_mins(1);
        }),
        &[],
    );
    town.admit("robin", "robin");
    town.runtime.block_on(async {
        let robin = writer(&town, "robin").await;
        let mut slow = robin.channel_open_session().await.unwrap();
        slow.exec(true, "git-receive-pack /").await.unwrap();
        let change = format!("{} {} refs/heads/main\0 report-status", "0".repeat(40), "1".repeat(40));
        let said = format!("{:04x}{change}0000PACK\0\0\0\x02\0\0\0\x09", change.len() + 4);
        slow.data_bytes(said.into_bytes()).await.unwrap();
        while !matches!(slow.wait().await, Some(ChannelMsg::Data { .. })) {}
        tokio::task::block_in_place(|| taken(&push(&town, &["main"])));
        assert!(!robin.is_closed());
    });
}

#[test]
fn a_build_past_its_limits_costs_only_itself() {
    let hungry = Town::with(|host| host.worker.memory = 2_000_000);
    let done = hungry.ssh("wren", &["hi.md"], b"Hi.\n");
    assert_eq!(done.code, 1);
    assert!(done.err.contains("too much memory; your files are kept"), "{}", done.err);
    let full = Town::with(|host| host.worker.output = 1);
    let done = full.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(done.code != 0 && done.err.contains("your site is as it was"), "{}", done.err);
    assert!(!done.err.contains(full.root()), "where the server keeps things is not a writer's business: {}", done.err);
    let slow = Town::with(|host| host.worker.time = Duration::from_nanos(1));
    let done = slow.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(done.code != 0 && done.err.contains("took more than"), "{}", done.err);
    let lost = Town::with(|host| host.worker.program = "/nowhere/ink".into());
    let done = lost.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(done.code != 0 && done.err.starts_with("\u{d7} something broke on this side"), "{}", done.err);
    assert_eq!(lost.sent("wren"), ["hi.md"]);
}
