//! The folders of every layout there has been, as `tests/ssh/folder.rs` made them, started on and served by this server;
//! and what it says to one it does not know.

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::path::Path;
use std::process::Command;

use insta_cmd::assert_cmd_snapshot;
use russh::keys::PrivateKey;
use russh::keys::ssh_key::LineEnding;
use russh::keys::ssh_key::private::Ed25519Keypair;

use crate::running::{Running, like};
use crate::server;

/// The key `tests/ssh` gives to `who`.
fn key(who: &str, path: &Path) {
    let mut seed = [0; 32];
    seed[..who.len()].copy_from_slice(who.as_bytes());
    PrivateKey::from(Ed25519Keypair::from_seed(&seed)).write_openssh_file(path, LineEnding::LF).unwrap();
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

pub fn page(running: &Running, host: &str, path: &str) -> String {
    let mut web = TcpStream::connect(running.at("http")).unwrap();
    write!(web, "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n").unwrap();
    let mut answer = Vec::new();
    web.read_to_end(&mut answer).unwrap();
    String::from_utf8_lossy(&answer).into_owned()
}

/// What `who` hears over ssh, and whether it went well.
fn ssh(folder: &Path, running: &Running, who: &str, words: &[&str]) -> (bool, String) {
    key(who, &folder.join(who));
    let port = running.at("ssh").parse::<std::net::SocketAddr>().unwrap().port();
    let mut client = Command::new("ssh");
    client.args(["-F", "none", "-i"]).arg(folder.join(who)).env_remove("SSH_AUTH_SOCK");
    for option in [
        "IdentitiesOnly=yes",
        "StrictHostKeyChecking=no",
        "UserKnownHostsFile=/dev/null",
        "LogLevel=ERROR",
        "SetEnv=NO_COLOR=1",
    ] {
        client.args(["-o", option]);
    }
    let done = client.args(["-p", &port.to_string(), "127.0.0.1"]).args(words).output().unwrap();
    (done.status.success(), String::from_utf8_lossy(&[done.stdout, done.stderr].concat()).into_owned())
}

#[test]
fn every_folder_there_was_is_started_on_and_served() {
    let layouts = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layout");
    let mut tried = 0;
    for layout in std::fs::read_dir(layouts).unwrap() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("ink");
        copy(&layout.unwrap().path(), &root);
        key("host", &root.join("host_key"));
        let mut running = Running::start(&folder, &[]);
        running.hear("no site is left to build");
        for (host, path, says) in [
            ("wren.localhost", "/first/", "The first post."),
            ("wren.localhost", "/notes/a/", "One."),
            ("wren.localhost", "/", "<title>wren's</title>"),
            ("robin.localhost", "/hi/", "Hello from robin."),
        ] {
            let answer = page(&running, host, path);
            assert!(answer.starts_with("HTTP/1.1 200") && answer.contains(says), "{host}{path}: {answer}");
        }
        for (host, path) in [("wren.localhost", "/later/"), ("heron.localhost", "/hi/"), ("mira.localhost", "/hi/")] {
            assert!(page(&running, host, path).starts_with("HTTP/1.1 404"), "{host}{path}");
        }
        let (ok, status) = ssh(folder.path(), &running, "wren", &[]);
        let draft = status.split_whitespace().find(|word| word.starts_with("/drafts/"));
        let draft = draft.unwrap_or_else(|| panic!("the draft has no address: {status}"));
        assert!(ok && page(&running, "wren.localhost", draft).contains("A draft."), "{status}");
        for (who, words, says) in [
            ("wren", &["keys"][..], "desk"),
            ("laptop", &["keys"], "laptop"),
            ("wren", &["stats", "all"], "since January 1, 1970"),
            ("wren", &["undo"], "notes/"),
        ] {
            let (ok, said) = ssh(folder.path(), &running, who, words);
            assert!(ok && said.contains(says), "{who} {words:?}: {said}");
        }
        let writers = server(&folder, &["writers"]).output().unwrap();
        let writers = String::from_utf8(writers.stdout).unwrap();
        for (who, says) in [("heron", "closed"), ("mira", "left"), ("robin", "from wren")] {
            assert!(writers.lines().any(|line| line.starts_with(who) && line.contains(says)), "{who}: {writers}");
        }
        let invites = server(&folder, &["invites"]).output().unwrap();
        assert!(String::from_utf8_lossy(&invites.stdout).contains("from the host"), "{invites:?}");
        drop(running.rest());
        tried += 1;
    }
    assert!(tried > 0, "there is no folder to start on");
}

#[test]
fn a_folder_of_a_newer_layout_is_refused_and_says_what_to_do() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("ink/layout"), r#"{"layout":7}"#).unwrap();
    assert_cmd_snapshot!("run-newer", server(&folder, &Running::WORDS));
    assert_cmd_snapshot!("key-list-newer", server(&folder, &["keys"]));
}

/// In a namespace of its own a test may mount, so there are two file systems wherever it runs. Without one it fails.
#[test]
fn a_scratch_on_another_disk_is_refused_before_anyone_sends_anything() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("ink/scratch")).unwrap();
    let mut apart = Command::new("unshare");
    apart.args(["--user", "--map-root-user", "--mount", "sh", "-c"]);
    apart.arg("mount -t tmpfs apart ink/scratch && echo mounted && exec \"$0\" \"$@\"");
    let done = like(apart, &server(&folder, &Running::WORDS)).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert_eq!(String::from_utf8_lossy(&done.stdout), "mounted\n", "this test needs a user namespace: {said}");
    assert!(!done.status.success() && said.contains("server.apart") && said.contains("ink/scratch"), "{said}");
}

/// `tests/early` is the folder that `tests/ssh/folder.rs` wrote before its shape was changed under the same number.
#[test]
fn a_folder_from_before_the_first_release_is_refused_and_left_as_it_is() {
    let folder = tempfile::tempdir().unwrap();
    let (early, root) = (Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/early"), folder.path().join("ink"));
    copy(&early, &root);
    let check = ["check", "--offline", "--domain=http://localhost", "--ssh.listen=127.0.0.1:0"];
    let check = [&check[..], &["--http.listen=127.0.0.1:0", "--disk.spare=0"]].concat();
    for (words, says) in [(&Running::WORDS[..], "server.early"), (&["writers"], "server.early"), (&check, "go back to")]
    {
        let done = server(&folder, words).output().unwrap();
        let said = String::from_utf8([done.stdout, done.stderr].concat()).unwrap();
        assert!(!done.status.success() && said.contains("from before the first release"), "{words:?}: {said}");
        assert!(said.contains(says) && said.contains("nothing in it was changed"), "{words:?}: {said}");
    }
    let same = Command::new("diff").arg("-r").args([early, root]).output().unwrap();
    assert!(same.status.success(), "{}", String::from_utf8_lossy(&same.stdout));
}

/// An upgrade cannot be taken back, so it waits for all else that a start needs: the server from before goes on where
/// this one could not.
#[test]
fn a_server_that_cannot_start_has_brought_nothing_forward() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = taken.local_addr().unwrap().to_string();
    let words = ["run", "--domain", "http://localhost", "--ssh.listen", "127.0.0.1:0", "--http.listen", &at];
    let done = server(&folder, &words).output().unwrap();
    assert!(String::from_utf8_lossy(&done.stderr).contains("server.listen"), "{done:?}");
    assert_eq!(std::fs::read_dir(folder.path().join("ink")).unwrap().count(), 0, "nothing was written in it");
}

/// A machine may restart while its disk is full. The server writes nothing at a start that is there already, so sites
/// are served as before.
#[test]
fn a_server_starts_again_on_a_full_disk() {
    let folder = tempfile::tempdir().unwrap();
    // The port ink tells of stays as it was, as it does where one is set.
    let words = ["--ssh.port", "22"];
    drop(Running::start(&folder, &words).stop());
    std::fs::create_dir(folder.path().join("full")).unwrap();
    let mut full = Command::new("unshare");
    full.args(["--user", "--map-root-user", "--mount", "sh", "-c"]);
    full.arg(
        "mount -t tmpfs -o size=1m full full && cp -a ink/. full && { dd if=/dev/zero of=full/ballast bs=4k 2>/dev/null; \
         exec \"$0\" \"$@\"; }",
    );
    let words = [&Running::WORDS[..], &words, &["--root", "full"]].concat();
    let mut running = Running::of(like(full, &server(&folder, &words)));
    assert!(page(&running, "localhost", "/.well-known/health").starts_with("HTTP/1.1 "));
    drop(running.rest());
}
