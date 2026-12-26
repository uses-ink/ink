use std::io::{Read as _, Write as _};
use std::net::TcpStream;

use ink_server::{Full, Layout};

use crate::running::Running;
use crate::{KEY, server};

#[path = "host/export.rs"]
mod export;
#[path = "host/monitor.rs"]
mod monitor;

/// What a command said on stdout, and whether it ended well.
fn said(folder: &tempfile::TempDir, words: &[&str]) -> (String, bool) {
    let done = server(folder, words).output().unwrap();
    (String::from_utf8(done.stdout).unwrap() + &String::from_utf8_lossy(&done.stderr), done.status.success())
}

#[test]
fn init_writes_a_file_once_and_the_server_starts_on_it() {
    let folder = tempfile::tempdir().unwrap();
    let (first, ended) = said(&folder, &["init", "--domain", "http://localhost"]);
    assert!(ended && first.contains("wrote ink.toml"), "{first}");
    let path = folder.path().join("ink.toml");
    let written = std::fs::read_to_string(&path).unwrap();
    let (again, ended) = said(&folder, &["init", "--domain", "http://elsewhere.example"]);
    assert!(ended && again.contains("stays as it is"), "{again}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), written);
    let ports = ["--ssh.listen=127.0.0.1:0", "--http.listen=127.0.0.1:0"];
    Running::of(server(&folder, &[&["run", "--config", "ink.toml"][..], &ports].concat()));
}

#[test]
fn a_first_start_says_what_comes_next_and_later_ones_do_not() {
    let folder = tempfile::tempdir().unwrap();
    let mut first = Running::start(&folder, &[]);
    first.hear("invites add --root ink");
    first.hear("join@localhost");
    let port = first.at("ssh").parse::<std::net::SocketAddr>().unwrap().port();
    drop(first);
    let invited = server(&folder, &["invites", "add"]).output().unwrap();
    let beside = String::from_utf8(invited.stderr).unwrap();
    assert!(beside.contains(&format!("ssh -p {port} join@localhost")), "{beside}");
    assert_eq!(String::from_utf8(invited.stdout).unwrap().lines().count(), 1);
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    let mut later = Running::start(&folder, &[]);
    let log = later.stop().join("\n");
    assert!(!log.contains("nobody has a site"), "{log}");
}

#[test]
fn of_two_keys_given_as_one_none_is_taken() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    // The second would pass for the comment of the first.
    let two = format!("{KEY}\n{KEY}\n");
    std::fs::write(folder.path().join("two.pub"), &two).unwrap();
    for words in [["keys", "add", "wren", "two.pub"], ["keys", "add", "wren", &two]] {
        let (why, ended) = said(&folder, &words);
        assert!(!ended && why.contains("server.several"), "{words:?}: {why}");
    }
    assert!(said(&folder, &["keys"]).0.contains("no keys yet"));
    // One key, with a comment before it.
    let noted = format!("# wren's laptop\n{KEY}\n");
    std::fs::write(folder.path().join("noted.pub"), &noted).unwrap();
    for words in [["keys", "add", "wren", "noted.pub"], ["keys", "add", "wren", &noted]] {
        let (why, ended) = said(&folder, &words);
        assert!(ended || why.contains("server.taken"), "{words:?}: {why}");
    }
    assert!(said(&folder, &["keys"]).0.starts_with("wren"));
}

#[test]
fn check_says_what_is_wrong_and_what_to_do() {
    let folder = tempfile::tempdir().unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = format!("--ssh.listen={}", taken.local_addr().unwrap());
    let words = ["check", "--offline", "--domain=http://localhost", "--http.listen=127.0.0.1:0", "--disk.spare=0"];
    let (found, ended) = said(&folder, &[&words[..], &[&busy]].concat());
    assert!(!ended, "{found}");
    for says in ["another program listens", "do: move what listens there", "a build was tried", "none has worked"] {
        assert!(found.contains(says), "{says}: {found}");
    }
    assert!(!folder.path().join("ink").exists(), "checking makes nothing");
    let (found, ended) = said(&folder, &[&words[..], &["--ssh.listen=127.0.0.1:0"]].concat());
    assert!(ended, "{found}");
    // What an update would do to the folder, as far as there is one to show: a newer one's is refused.
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("ink/layout"), "{\"layout\":99}").unwrap();
    let (newer, ended) = said(&folder, &[&words[..], &["--ssh.listen=127.0.0.1:0"]].concat());
    assert!(!ended && newer.contains("of a newer ink-server") && newer.contains("or a later one"), "{newer}");
    std::fs::remove_dir_all(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("done"), "").unwrap();
    let marked = [&words[..], &["--ssh.listen=127.0.0.1:0", "--backup.mark=done"]].concat();
    assert!(said(&folder, &marked).0.contains("the last one was less than an hour ago"));
}

#[test]
fn check_knows_the_ports_of_a_running_server_are_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let running = Running::start(&folder, &[]);
    let (ssh, http) = (format!("--ssh.listen={}", running.at("ssh")), format!("--http.listen={}", running.at("http")));
    let words = ["check", "--offline", "--domain=http://localhost", "--disk.spare=0", &ssh, &http];
    let (found, ended) = said(&folder, &words);
    assert!(ended && found.contains("is the running server's"), "{found}");
    let (well, ended) = said(&folder, &["health", &http]);
    assert!(ended && well.contains("ok"), "{well}");
    // At every name, and to be read only.
    for (words, answer) in [("GET", "200 OK"), ("POST", "405 Method Not Allowed")] {
        let mut asked = TcpStream::connect(running.at("http")).unwrap();
        let text = format!("{words} /.well-known/health HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n");
        asked.write_all(text.as_bytes()).unwrap();
        let mut got = String::new();
        asked.read_to_string(&mut got).unwrap();
        assert!(got.starts_with(&format!("HTTP/1.1 {answer}")) && (words == "POST" || got.ends_with("ok\n")), "{got}");
    }
    let (status, _) = said(&folder, &["status", "--json"]);
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["running"], true);
    drop(running);
    let (none, ended) = said(&folder, &["health", &http]);
    assert!(!ended && none.contains("server.unwell"), "{none}");
}

#[test]
fn status_counts_writers_and_says_the_server_is_not_running() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    assert!(said(&folder, &["keys", "add", "wren", "wren.pub"]).1);
    assert!(said(&folder, &["invites", "add"]).1);
    let (status, ended) = said(&folder, &["status", "--json", "--backup.mark=no"]);
    assert!(ended, "{status}");
    let status: serde_json::Value = serde_json::from_str(&status).unwrap();
    assert_eq!(status["running"], false);
    assert_eq!(status["writers"], serde_json::json!({ "here": 1, "gone": 0, "invites": 1, "unread": 0 }));
    assert_eq!(status["backup"], serde_json::json!({ "at": null, "old": true }));
    assert!(said(&folder, &["status"]).0.contains("1 here, 0 gone, 1 invites open"));
}

#[test]
fn status_says_when_there_was_no_room_for_readers() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    assert!(said(&folder, &["status"]).0.contains("always had room"));
    let layout = Layout::new(camino::Utf8Path::from_path(folder.path()).unwrap().join("ink"));
    std::fs::create_dir_all(layout.scratch()).unwrap();
    layout.publish_full(&Full { at: jiff::Timestamp::UNIX_EPOCH, all: 1000, one: 998 }).unwrap();
    let said = said(&folder, &["status"]).0;
    assert!(said.contains("last too many 1970-01-01 00:00 UTC: 1000 at once, 998 of them from one address"), "{said}");
}

#[test]
fn no_color_leaves_out_colour_that_was_forced() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let words =
        ["check", "--offline", "--domain=http://localhost", "--ssh.listen=127.0.0.1:0", "--http.listen=127.0.0.1:0"];
    let coloured = server(&folder, &words).env("CLICOLOR_FORCE", "1").output().unwrap().stdout;
    assert!(coloured.contains(&0x1b));
    let plain = server(&folder, &[&words[..], &["--no-color"]].concat()).env("CLICOLOR_FORCE", "1").output().unwrap();
    assert!(!plain.stdout.contains(&0x1b) && !plain.stdout.is_empty());
}

#[test]
fn check_says_of_a_failed_build_what_that_failure_says_to_do_and_no_place_in_ink() {
    let folder = tempfile::tempdir().unwrap();
    let ink = folder.path().join("ink-no");
    std::fs::write(&ink, "#!/bin/sh\necho 'error: out of luck' >&2\nexit 3\n").unwrap();
    std::fs::set_permissions(&ink, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    let words = ["check", "--offline", "--domain=http://localhost", "--ssh.listen=127.0.0.1:0", "--disk.spare=0"];
    let (found, ended) =
        said(&folder, &[&words[..], &["--http.listen=127.0.0.1:0", "--build.program=ink-no"]].concat());
    assert!(!ended && found.contains("out of luck"), "{found}");
    assert!(found.contains("do: what it said names the cause"), "{found}");
    assert!(!found.contains(".rs:") && !found.contains("Linux 5.19"), "{found}");
}

#[test]
fn a_size_without_its_unit_and_no_invites_at_all_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    for words in [
        &["check", "--domain=http://localhost", "--writer.folder=250"][..],
        &["writers", "room", "wren", "250"],
        &["invites", "add", "0"],
    ] {
        let done = server(&folder, words).output().unwrap();
        let why = String::from_utf8_lossy(&done.stderr);
        assert_eq!(done.status.code(), Some(2), "{words:?}: {why}");
        assert!(why.contains("say the unit") || why.contains("zero"), "{words:?}: {why}");
    }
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
