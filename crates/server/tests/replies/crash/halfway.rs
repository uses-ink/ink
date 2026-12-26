//! A server killed in the middle of what a writer asked for, and what a real start makes of it.

use std::io::Write as _;
use std::process::Command;
use std::time::Duration;

use rustix::fs::{CWD, FileType, Mode, mknodat};

use crate::place::Place;
use crate::running::{Running, like};
use crate::server;
use crate::soon::soon;

/// Asks for something, and waits until the answer or the end of the connection: whether it was done.
fn ask(place: &Place, running: &Running, what: &str, text: &str) -> bool {
    let mut client = place.send(running, what);
    client.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    client.wait().unwrap().success()
}

#[test]
fn a_leave_that_was_cut_off_is_finished_by_the_next_start() {
    let place = Place::new();
    let mut running = place.start();
    assert!(ask(&place, &running, "hi.md", "Hi.\n"));
    place.settled();
    // Read once they are marked and their site is down, before anything they sent is deleted; the server waits for who
    // writes to it.
    let gate = place.at("ink/writers/wren/domain");
    mknodat(CWD, &gate, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
    let mut client = place.send(&running, "leave wren");
    drop(client.stdin.take());
    let about = || std::fs::read_to_string(place.at("ink/writers/wren/about")).unwrap();
    soon("nobody left", || about().contains("left"));
    soon("the site is up still", || !place.at("ink/scratch/builds/wren/site").exists());
    running.child.kill().unwrap();
    running.child.wait().unwrap();
    assert!(!client.wait().unwrap().success());
    let keys = || std::fs::read_dir(place.at("ink/keys")).unwrap().count();
    assert!(place.at("ink/writers/wren/folder/hi.md").exists() && keys() == 1);

    // Nor does anyone read what is still to be deleted.
    let waiting = place.start();
    let answer = waiting.read("/hi/");
    assert!(!answer.starts_with("HTTP/1.1 200") && !answer.contains("Hi."), "{answer}");
    drop(waiting);
    std::fs::remove_file(gate).unwrap();
    let _running = place.start();
    // The keys go last.
    soon("they are here still", || keys() == 0);
    let left = std::fs::read_dir(place.at("ink/writers/wren")).unwrap().map(|one| one.unwrap().file_name());
    assert_eq!(left.collect::<Vec<_>>(), ["about"]);
    assert!(!place.at("ink/scratch/writers/wren").exists() && !place.at("ink/scratch/builds/wren").exists());
}

/// A server that cannot swap two folders, with `then` at the second rename of each thread: of an undo's three, the one
/// before which there is no folder of wren's at its place.
fn without_swaps(place: &Place, then: &str) -> Running {
    let mut strace = Command::new("strace");
    strace.args(["-f", "-qq", "--kill-on-exit", "-o", "/dev/null"]);
    strace.args(["-e", "trace=?rename,?renameat,?renameat2", "-e", "inject=?renameat2:error=EINVAL"]);
    strace.arg("-e").arg(format!("inject=?rename,?renameat:{then}:when=2"));
    Running::of(like(strace, &server(&place.0, &Running::WORDS)))
}

#[test]
fn an_undo_is_over_before_the_host_deletes_its_writer() {
    const HELD: Duration = Duration::from_secs(1);
    let place = Place::new();
    let running = place.start();
    for text in ["One.\n", "Two.\n"] {
        assert!(ask(&place, &running, "hi.md", text));
        place.settled();
    }
    drop(running);
    let running = without_swaps(&place, &format!("delay_enter={}", HELD.as_micros()));
    let mut client = place.send(&running, "undo");
    drop(client.stdin.take());
    soon("nothing was set aside", || place.at("ink/writers/wren/aside").exists());
    let start = tokio::time::Instant::now();
    for change in ["close", "delete"] {
        assert!(server(&place.0, &["writers", change, "wren"]).status().unwrap().success());
    }
    assert!(start.elapsed() > HELD / 2, "the host met the folder on its way");
    client.wait().unwrap();
    soon("something of them came back", || {
        let left = std::fs::read_dir(place.at("ink/writers/wren")).unwrap().map(|one| one.unwrap().file_name());
        let made = ["writers", "builds"].map(|of| place.at("ink/scratch").join(of).join("wren").exists());
        left.collect::<Vec<_>>() == ["about"] && made == [false; 2]
    });
}

#[test]
fn an_undo_that_was_cut_off_loses_nothing() {
    let place = Place::new();
    let running = place.start();
    for text in ["One.\n", "Two.\n"] {
        assert!(ask(&place, &running, "hi.md", text));
        place.settled();
    }
    drop(running);
    let text = |of: &str| std::fs::read_to_string(place.at("ink/writers/wren").join(of).join("hi.md")).ok();

    let mut running = without_swaps(&place, "signal=KILL");
    assert!(!ask(&place, &running, "undo", ""), "it was not killed");
    assert!(!running.child.wait().unwrap().success());
    assert_eq!((text("folder"), text("aside").as_deref()), (None, Some("Two.\n")), "in the middle");

    let mut running = place.start();
    assert!(running.hear("built handle=").contains("live=true"));
    assert!(place.page().contains("Two.") && text("aside").is_none());
    place.settled();
    assert!(ask(&place, &running, "undo", ""));
    assert_eq!(text("folder").as_deref(), Some("One.\n"));
    assert!(place.page().contains("One."));
}
