//! What the `ink-server` binary says and does, from a shell.

#![cfg(test)]

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::process::Command;

use insta_cmd::assert_cmd_snapshot;
use running::Running;

#[path = "replies/config.rs"]
mod config;
#[path = "replies/crash.rs"]
mod crash;
#[path = "replies/domain.rs"]
mod domain;
#[path = "replies/home.rs"]
mod home;
#[path = "replies/host.rs"]
mod host;
#[path = "replies/layout.rs"]
mod layout;
#[path = "replies/log.rs"]
mod log;
#[path = "replies/paste.rs"]
mod paste;
#[path = "replies/place.rs"]
mod place;
#[path = "replies/remove.rs"]
mod remove;
#[path = "replies/running.rs"]
mod running;
#[path = "replies/soon.rs"]
mod soon;
#[path = "replies/stop.rs"]
mod stop;
#[path = "replies/stray.rs"]
mod stray;

const KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIqI4910CfGV/VLbLTy6XXLKZwm/HZQSG/N0iAG0D29c wren@home";

fn server(folder: &tempfile::TempDir, words: &[&str]) -> Command {
    let mut server = Command::new(env!("CARGO_BIN_EXE_ink-server"));
    server.args(words).current_dir(folder.path()).env_clear().env("INK_ROOT", "ink");
    server
}

#[test]
fn help() {
    let folder = tempfile::tempdir().unwrap();
    for (name, words) in [
        ("ink-server", &["--help"][..]),
        ("run", &["run", "--help"]),
        ("keys", &["keys", "--help"]),
        ("writers", &["writers", "--help"]),
        ("invites", &["invites", "--help"]),
        ("init", &["init", "--help"]),
        ("check", &["check", "--help"]),
        ("status", &["status", "--help"]),
        ("health", &["health", "--help"]),
    ] {
        assert_cmd_snapshot!(format!("help-{name}"), server(&folder, words));
    }
}

#[test]
fn keys() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("no.pub"), "no key").unwrap();
    assert_cmd_snapshot!("key-add", server(&folder, &["keys", "add", "wren", "wren.pub"]));
    assert_cmd_snapshot!("key-list", server(&folder, &["keys"]));
    for (words, says) in [
        (&["keys", "add", "robin", "wren.pub"][..], "already belongs to wren"),
        (&["keys", "add", "www", "wren.pub"], "keeps for itself"),
        (&["keys", "add", "robin", "gone.pub"], "server.file"),
        (&["keys", "add", "robin", "wren.pub", "--root", "no.pub"], "server.keep"),
        (&["keys", "add", "../x", "wren.pub"], "letters a to z"),
        (&["keys", "add", "robin", "no.pub"], "server.key"),
    ] {
        let done = server(&folder, words).output().unwrap();
        assert!(!done.status.success());
        assert!(String::from_utf8_lossy(&done.stderr).contains(says), "{words:?}: {done:?}");
    }
    let full = std::fs::File::options().write(true).open("/dev/full").unwrap();
    let mute = server(&folder, &["keys"]).stdout(full).output().unwrap();
    assert!(String::from_utf8_lossy(&mute.stderr).contains("server.reply"), "{mute:?}");
    assert_cmd_snapshot!("key-remove", server(&folder, &["keys", "remove", "wren.pub"]));
    assert_cmd_snapshot!("key-list-none", server(&folder, &["keys"]));
    assert_cmd_snapshot!("nowhere", server(&folder, &["keys", "--root", "nowhere"]));
    assert_cmd_snapshot!("foreign", server(&folder, &["keys", "--root", "/"]));
    for words in [&["keys", "add", "robin", "wren.pub"][..], &["invites", "add"]] {
        assert!(!server(&folder, &[words, &["--root", "nowhere"]].concat()).status().unwrap().success());
        assert!(!folder.path().join("nowhere").exists(), "a mistyped root is not made");
    }
}

#[test]
fn writers() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let done = |words: &[&str]| server(&folder, words).output().unwrap();
    assert!(done(&["keys", "add", "wren", "wren.pub"]).status.success());
    let made = String::from_utf8(done(&["invites", "add", "3"]).stdout).unwrap();
    assert!(made.lines().count() == 3 && made.lines().all(|invite| invite.split('-').count() == 4), "{made}");
    assert_cmd_snapshot!("writer-list", server(&folder, &["writers"]));
    assert!(done(&["writers", "room", "wren", "1GiB"]).stdout.starts_with(b"wren may hold 1 GiB"));
    assert!(done(&["writers", "room", "wren"]).stdout.starts_with(b"wren may hold what everyone may"));
    assert_cmd_snapshot!("writer-close", server(&folder, &["writers", "close", "wren"]));
    assert_eq!(done(&["writers"]).stdout, b"wren  from the host  closed  nothing sent\n");
    let listed = String::from_utf8(done(&["invites"]).stdout).unwrap();
    assert!(listed.lines().count() == 3 && listed.lines().all(|line| line.ends_with("  from the host")), "{listed}");
    for (at, invite) in made.lines().enumerate() {
        let gone = done(&["invites", "remove", invite]);
        assert!(gone.status.success() && gone.stdout.ends_with(b" lets nobody in\n"), "{at}: {gone:?}");
    }
    assert_eq!(done(&["invites"]).stderr, b"no invite is open\n");
    for (words, says) in [
        (["keys", "add", "wren", "wren.pub"], "server.closed"),
        (["writers", "close", "robin", "--root=ink"], "server.nobody"),
    ] {
        let done = done(&words);
        assert!(!done.status.success() && String::from_utf8_lossy(&done.stderr).contains(says), "{words:?}: {done:?}");
    }
    assert_cmd_snapshot!("writer-reopen", server(&folder, &["writers", "reopen", "wren"]));
    let early = done(&["writers", "delete", "wren"]);
    assert!(!early.status.success() && String::from_utf8_lossy(&early.stderr).contains("server.open"), "{early:?}");
    assert!(done(&["writers", "close", "wren"]).status.success());
    assert_cmd_snapshot!("writer-delete", server(&folder, &["writers", "delete", "wren"]));
    assert_eq!(done(&["keys"]).stdout, b"", "their keys are gone too");
    assert_cmd_snapshot!("writer-reopen-left", server(&folder, &["writers", "reopen", "wren"]));
    assert!(done(&["keys", "add", "wren", "wren.pub"]).status.success());
}

#[test]
fn a_server_that_cannot_build_does_not_start() {
    let folder = tempfile::tempdir().unwrap();
    let run = [
        "run",
        "--domain",
        "http://localhost",
        "--ssh.listen",
        "127.0.0.1:0",
        "--http.listen",
        "127.0.0.1:0",
        "--build.program",
    ];
    let ink = folder.path().join("ink-no");
    std::fs::write(&ink, "#!/bin/sh\necho 'error[cli.confine]: no' >&2\nexit 3\n").unwrap();
    std::fs::set_permissions(&ink, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    assert_cmd_snapshot!("run-cannot-build", server(&folder, &[&run[..], &["ink-no"]].concat()));
}

#[test]
fn a_server_runs_until_it_is_told_to_stop() {
    let folder = tempfile::tempdir().unwrap();
    let mut running = Running::start(&folder, &[]);
    let mut ssh = TcpStream::connect(running.at("ssh")).unwrap();
    let mut hello = [0; 11];
    ssh.read_exact(&mut hello).unwrap();
    assert_eq!(&hello, b"SSH-2.0-ink");
    drop(ssh);
    let mut front = TcpStream::connect(running.at("http")).unwrap();
    front.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    let port = running.at("ssh").parse::<std::net::SocketAddr>().unwrap().port();
    let mut page = String::new();
    front.read_to_string(&mut page).unwrap();
    assert!(page.contains(&format!("ssh -p {port} join@localhost")), "it says how to reach it: {page}");
    let mut web = TcpStream::connect(running.at("http")).unwrap();
    web.write_all(b"GET / HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut answer = String::new();
    web.read_to_string(&mut answer).unwrap();
    assert!(
        answer.starts_with("HTTP/1.1 404") && answer.contains("nobody made one at this name, or it is gone."),
        "{answer}"
    );
    let second = server(&folder, &Running::WORDS).output().unwrap();
    assert!(!second.status.success() && String::from_utf8_lossy(&second.stderr).contains("another server"));
    let (elsewhere, ssh) = (tempfile::tempdir().unwrap(), running.at("ssh"));
    let words = ["run", "--domain", "http://localhost", "--ssh.listen", &ssh, "--http.listen", "127.0.0.1:0"];
    let third = server(&elsewhere, &words).output().unwrap();
    assert!(String::from_utf8_lossy(&third.stderr).contains("server.listen"), "{third:?}");
    let pid = rustix::process::Pid::from_child(&running.child);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).unwrap();
    assert!(running.child.wait().unwrap().success());
}

#[test]
fn what_does_the_servers_work_fails_as_ink_does() {
    let folder = tempfile::tempdir().unwrap();
    let words = ["unpack", "none", "none", "--tip", "0000000000000000000000000000000000000000"];
    let limits = ["--max-files", "1", "--max-file-bytes", "1B", "--max-memory", "100000000B"];
    let done = server(&folder, &[&words[..], &limits].concat()).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert_eq!(done.status.code(), Some(3), "{said}");
    assert!(said.contains("error[cli.unpack]"), "{said}");
}
