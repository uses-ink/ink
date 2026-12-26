//! Nobody is told that a change is done before its name is on the disk: where the sync of the folder fails, every way
//! to change it says that it did not work.

use std::io::Write as _;
use std::process::{Command, Stdio};

use crate::place::Place;
use crate::running::{Running, like};
use crate::server;

/// Runs a client of this machine against the server, and whether it says it was done.
fn done(place: &Place, running: &Running, program: &str, words: &[&str], input: &str) -> bool {
    let at = running.at("ssh");
    let (host, port) = at.split_once(':').unwrap();
    let key = place.at("wren").display().to_string();
    let port = format!("Port={port}");
    let mut options = vec!["-F", "none", "-i", &key];
    for option in [&port, "IdentitiesOnly=yes", "StrictHostKeyChecking=no", "UserKnownHostsFile=/dev/null"] {
        options.extend(["-o", option]);
    }
    let ssh = format!("ssh {}", options.join(" "));
    let mut client = Command::new(program);
    match program {
        "rsync" => client.args(["-r", "-e", &ssh]).args(words).arg(format!("{host}:/")),
        "git" => client.env("GIT_SSH_COMMAND", &ssh).env("GIT_CONFIG_GLOBAL", "/dev/null").args(words),
        "scp" => client.args(&options).args(words).arg(format!("{host}:/")),
        "sftp" => client.args(&options).args(["-b", "-", host]),
        _ => client.args(&options).arg(host).args(words),
    };
    client.current_dir(place.0.path()).env_remove("SSH_AUTH_SOCK");
    let mut child = client.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    // One that is refused may stop reading.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait().unwrap().success()
}

/// A repository with one commit of one file, and where it is pushed to.
fn repository(place: &Place) {
    std::fs::create_dir(place.at("repo")).unwrap();
    std::fs::write(place.at("repo/pushed.md"), "Pushed.\n").unwrap();
    for words in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["commit", "-q", "-m", "a"]] {
        let mut git = Command::new("git");
        git.args(["-c", "user.name=wren", "-c", "user.email=wren@localhost"]).args(words);
        git.current_dir(place.at("repo")).env("GIT_CONFIG_GLOBAL", "/dev/null");
        assert!(git.status().unwrap().success());
    }
}

#[test]
fn nothing_is_told_done_while_its_name_may_not_be_on_the_disk() {
    let place = Place::new();
    let running = place.start();
    for name in ["kept.md", "moved.md", "gone.md", "taken.md"] {
        assert!(done(&place, &running, "ssh", &[name], "There.\n"));
    }
    place.settled();
    drop(running);
    for name in ["rsynced.md", "copied.md", "old.md", "put.md"] {
        std::fs::write(place.at(name), "New.\n").unwrap();
    }
    repository(&place);
    let folder = place.at("ink/writers/wren/folder").canonicalize().unwrap();

    let mut strace = Command::new("strace");
    strace.args([
        "-f",
        "-qq",
        "--kill-on-exit",
        "-o",
        "/dev/null",
        "-e",
        "trace=fsync",
        "-e",
        "inject=fsync:error=EIO",
    ]);
    strace.arg("-P").arg(&folder);
    let running = Running::of(like(strace, &server(&place.0, &Running::WORDS)));
    let url = format!("ssh://{}/", running.at("ssh"));
    let told: Vec<_> = [
        ("a pipe", "ssh", &["piped.md"][..], "New.\n"),
        ("rsync", "rsync", &["rsynced.md"], ""),
        ("scp", "scp", &["copied.md"], ""),
        ("scp -O", "scp", &["-O", "old.md"], ""),
        ("sftp put", "sftp", &[], "put put.md\n"),
        ("sftp mkdir", "sftp", &[], "mkdir more\n"),
        ("sftp rename", "sftp", &[], "rename moved.md elsewhere.md\n"),
        ("sftp rm", "sftp", &[], "rm gone.md\n"),
        ("sftp rmdir", "sftp", &[], "rmdir more\n"),
        ("mv", "ssh", &["mv", "kept.md", "kept-on.md"], ""),
        ("rm", "ssh", &["rm", "taken.md"], ""),
        ("git push", "git", &["-C", "repo", "push", "-q", &url, "main"], ""),
    ]
    .into_iter()
    .filter(|(_, program, words, input)| done(&place, &running, program, words, input))
    .map(|(way, ..)| way)
    .collect();
    assert_eq!(told, Vec::<&str>::new(), "told done though the folder could not be synced");
}
