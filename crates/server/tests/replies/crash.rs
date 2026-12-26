//! What is left of a server that was killed, as when its machine runs out of memory.

#[path = "crash/broken.rs"]
mod broken;
#[path = "crash/halfway.rs"]
mod halfway;
#[path = "crash/unsynced.rs"]
mod unsynced;

use std::io::{BufRead as _, Read as _, Write as _};
use std::process::Stdio;

use rustix::fs::{CWD, FileType, Mode, mknodat};

use crate::place::Place;
use crate::running::Running;
use crate::server;
use crate::soon::soon;

#[test]
fn a_killed_server_leaves_whole_files_and_builds_them_when_it_is_back() {
    let place = Place::new();
    let mut running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"The first.\n").unwrap();
    assert!(first.wait().unwrap().success());
    place.settled();

    mknodat(CWD, place.at("ink/gate"), FileType::Fifo, Mode::RUSR | Mode::WUSR, 0).unwrap();
    let mut half = place.send(&running, "half.md");
    let mut more = half.stdin.take().unwrap();
    more.write_all(b"Not all of").unwrap();
    let mut second = place.send(&running, "hi.md");
    second.stdin.take().unwrap().write_all(b"The second.\n").unwrap();
    // Opened once the build has begun.
    std::fs::File::open(place.at("ink/gate")).unwrap().read_exact(&mut [0]).unwrap();
    running.child.kill().unwrap();
    running.child.wait().unwrap();
    assert!(!second.wait().unwrap().success() && !half.wait().unwrap().success());
    assert!(place.page().contains("The first."), "a site is there whatever happens");

    std::fs::remove_file(place.at("ink/gate")).unwrap();
    let mut running = place.start();
    let built = running.hear("built handle=");
    assert!(built.contains("live=true"), "{built}");
    assert!(place.page().contains("The second."));
    assert!(!place.at("ink/writers/wren/folder/half.md").exists());
    assert_eq!(std::fs::read_dir(place.at("ink/scratch/writers/wren/uploads")).unwrap().count(), 0);
}

#[test]
fn a_backup_needs_none_of_what_was_made() {
    let place = Place::new();
    let running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(first.wait().unwrap().success());
    place.settled();
    drop(running);
    // The build that runs after a site is live ends a moment after its server.
    soon("a build still writes there", || std::fs::remove_dir_all(place.at("ink/scratch")).is_ok());
    let mut running = place.start();
    assert!(running.hear("built handle=").contains("live=true"));
    assert!(place.page().contains("Hi."));
}

#[test]
fn one_closed_as_the_machine_went_down_is_taken_down_at_the_start() {
    let place = Place::new();
    let mut running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(first.wait().unwrap().success());
    running.child.kill().unwrap();
    running.child.wait().unwrap();
    // What a close leaves that got no further than its mark.
    std::fs::rename(place.at("ink/scratch/builds/wren/site"), place.at("kept")).unwrap();
    assert!(server(&place.0, &["writers", "close", "wren"]).status().unwrap().success());
    std::fs::create_dir_all(place.at("ink/scratch/builds/wren")).unwrap();
    std::fs::rename(place.at("kept"), place.at("ink/scratch/builds/wren/site")).unwrap();
    let running = place.start();
    soon("it is served still", || !place.at("ink/scratch/builds/wren/site").exists());
    drop(running);
}

#[test]
fn another_ink_builds_every_site_again() {
    let place = Place::new();
    let running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(first.wait().unwrap().success());
    place.settled();
    drop(running);
    let gated = std::fs::read_to_string(place.at("gated")).unwrap();
    std::fs::write(place.at("gated"), gated + "# another\n").unwrap();
    let mut running = place.start();
    running.hear("made by another program");
    assert!(running.hear("built handle=").contains("live=true"));
}

#[test]
fn a_site_nobody_can_read_is_built_again() {
    let place = Place::new();
    let running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(first.wait().unwrap().success());
    place.settled();
    drop(running);
    std::fs::write(place.at("ink/scratch/builds/wren/site/pack"), "of another ink").unwrap();
    let mut running = place.start();
    assert!(running.hear("built handle=").contains("live=true"));
    assert!(place.page().contains("Hi."));
}

/// For the systems that cannot confine a build, which this one can: so only that it runs, and says what it is.
#[test]
fn a_server_told_not_to_confine_says_so() {
    let place = Place::new();
    let mut child = server(&place.0, &[&Running::WORDS[..], &["--build.confine=none"]].concat());
    let mut child = child.stderr(Stdio::piped()).spawn().unwrap();
    let mut said = std::io::BufReader::new(child.stderr.take().unwrap()).lines().map(Result::unwrap);
    assert!(said.by_ref().take_while(|line| !line.contains("ink is up")).any(|line| line.contains("every file")));
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn what_a_system_lacks_to_confine_builds_is_in_the_log() {
    let place = Place::new();
    let ink = env!("CARGO_BIN_EXE_ink-server");
    let lacking = format!("#!/bin/sh\necho 'no walls here' >&2\nexec '{ink}' \"$@\"\n");
    std::fs::write(place.at("gated"), lacking).unwrap();
    let words = [&Running::WORDS[..], &["--build.program", "gated", "--build.confine=most"]].concat();
    let mut child = server(&place.0, &words).stderr(Stdio::piped()).spawn().unwrap();
    let said = std::io::BufReader::new(child.stderr.take().unwrap()).lines().map(Result::unwrap);
    let said: Vec<_> = said.take_while(|line| !line.contains("ink is up")).collect();
    assert!(said.iter().any(|line| line.contains("no walls here")), "{said:?}");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_server_builds_as_it_was_started_when_another_is_put_in_its_place() {
    let place = Place::new();
    let own = place.at("ink-server");
    std::fs::copy(env!("CARGO_BIN_EXE_ink-server"), &own).unwrap();
    let mut server = std::process::Command::new(&own);
    server.args(Running::WORDS).args(["--build.ready.time", "0s"]);
    server.current_dir(place.0.path()).env_clear().env("INK_ROOT", "ink");
    let running = Running::of(server);
    std::fs::write(place.at("next"), "#!/bin/sh\nexit 3\n").unwrap();
    std::fs::rename(place.at("next"), &own).unwrap();
    let mut sent = place.send(&running, "hi.md");
    writeln!(sent.stdin.take().unwrap(), "Still here.").unwrap();
    assert!(sent.wait().unwrap().success());
    assert!(place.page().contains("Still here."));
}
