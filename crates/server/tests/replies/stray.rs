//! What a restore, a stray `touch` or a wrong `chmod` leaves among the writers, and a server that starts on it.

use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{PermissionsExt, symlink};

use crate::layout::page;
use crate::place::Place;
use crate::running::Running;
use crate::server;

/// What each bad thing here is called in what the server says.
const BAD: [&str; 6] =
    ["writers/finch/who", "writers/heron", "writers/lark", "writers/mira", "writers/robin/folder", "writers/Old Wren"];

/// A file, a link, a broken `who`, a folder nobody may look into and one whose files are elsewhere, each with a handle for
/// its name, and a folder that has none.
fn litter(place: &Place) {
    let at = |name: &str| place.at("ink/writers").join(name);
    std::fs::write(at("heron"), "").unwrap();
    symlink(at("wren"), at("lark")).unwrap();
    for (name, text) in [("finch", "{"), ("mira", "{}")] {
        std::fs::create_dir_all(at(name).join("folder")).unwrap();
        std::fs::write(at(name).join("who"), text).unwrap();
    }
    for folder in ["robin", "Old Wren"] {
        std::fs::create_dir_all(at(folder)).unwrap();
    }
    std::fs::copy(at("wren/who"), at("robin/who")).unwrap();
    std::fs::create_dir(place.at("elsewhere")).unwrap();
    symlink(place.at("elsewhere"), at("robin/folder")).unwrap();
    std::fs::set_permissions(at("mira"), PermissionsExt::from_mode(0o000)).unwrap();
    assert!(std::fs::read_dir(at("mira")).is_err(), "this test needs a user whom a mode stops");
}

#[test]
fn whatever_lies_among_the_writers_the_others_are_served_and_built() {
    let place = Place::new();
    let mut running = place.start();
    let mut client = place.send(&running, "hi.md");
    client.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(client.wait().unwrap().success());
    place.settled();
    running.stop();
    drop(running);
    litter(&place);
    let halves = ["keys", "writers/wren"].map(|folder| place.at("ink").join(folder).join(".half-a"));
    for half in &halves {
        std::fs::write(half, "never whole").unwrap();
    }

    // One name that is no text costs its writer nothing.
    let nameless = place.at("ink/writers/wren/folder").join(std::ffi::OsStr::from_bytes(b"\xff.md"));
    std::fs::write(&nameless, "The host's.").unwrap();

    // Twice: once with the site there, and once with nothing of it left but what was sent.
    for scratch in [true, false] {
        if !scratch {
            std::fs::remove_dir_all(place.at("ink/scratch")).unwrap();
        }
        let mut running = place.start();
        if !scratch {
            running.hear("no site is left to build");
        }
        let hi = page(&running, "wren.localhost", "/hi/");
        assert!(hi.starts_with("HTTP/1.1 200") && hi.contains("Hi."), "{hi}");
        let log = running.stop().join("\n");
        assert!(running.child.wait().unwrap().success(), "{log}");
        assert!(!halves.iter().any(|half| half.exists()), "{log}");
        assert!(!scratch || BAD.iter().all(|bad| log.contains(bad)), "{log}");
    }

    let said = |words: &[&str]| {
        let done = server(&place.0, words).output().unwrap();
        let [out, err] = [done.stdout, done.stderr].map(|text| String::from_utf8(text).unwrap());
        (done.status.success(), out, err)
    };
    let ports = ["--ssh.listen=127.0.0.1:0", "--http.listen=127.0.0.1:0", "--disk.spare=0"];
    let (ended, found, _) = said(&[&["check", "--offline", "--domain=http://localhost"][..], &ports].concat());
    assert!(!ended && BAD.iter().all(|bad| found.contains(bad)), "{found}");
    assert!(nameless.exists() && found.contains("wren/folder/\u{fffd}.md is on no site"), "{found}");
    let (ended, there, bad) = said(&["writers"]);
    assert!(!ended && there.starts_with("wren") && there.lines().count() == 1, "{there}");
    assert!(BAD.iter().all(|name| bad.contains(name)) && bad.matches("server.stray").count() == 4, "{bad}");
    assert!(bad.matches("server.illegible").count() == 2, "{bad}");
    assert!(!bad.contains("space"), "none of this is about room: {bad}");
    assert!(said(&["invites", "add"]).0);
    let (ended, invites, _) = said(&["invites"]);
    assert!(ended && invites.lines().count() == 1, "an invite of the host's has to do with none of them: {invites}");
    let (ended, status, _) = said(&["status"]);
    assert!(ended && status.contains("1 here") && status.contains("6 cannot be read"), "{status}");
    std::fs::set_permissions(place.at("ink/writers/mira"), PermissionsExt::from_mode(0o700)).unwrap();
}

#[test]
fn a_name_of_a_file_cannot_steer_the_terminal_of_who_asks_about_it() {
    let folder = tempfile::tempdir().unwrap();
    let ink = folder.path().join("ink");
    for folders in ["writers/\u{1b}[2J\nfine", "blocked"] {
        std::fs::create_dir_all(ink.join(folders)).unwrap();
    }
    std::fs::write(ink.join("blocked/\u{1b}]0;mine\u{7}\nfine"), "").unwrap();
    // `check` lists what is among the writers only in a folder of the layout it writes.
    assert!(server(&folder, &["invites", "add"]).status().unwrap().success());
    let check = ["check", "--offline", "--domain=http://localhost", "--ssh.listen=127.0.0.1:0", "--disk.spare=0"];
    let check = [&check[..], &["--http.listen=127.0.0.1:0"]].concat();
    for words in [&check[..], &["domains"], &["writers"]] {
        let done = server(&folder, words).output().unwrap();
        let said = String::from_utf8([done.stdout, done.stderr].concat()).unwrap();
        assert!(said.contains("\\u{1b}") && !said.contains(['\u{1b}', '\u{7}']), "{words:?}: {said:?}");
        assert!(!said.lines().any(|line| line.starts_with("fine")), "{words:?}: {said:?}");
    }
}

#[test]
fn a_server_does_not_start_as_an_empty_one_where_nobody_can_be_read() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("ink/writers/wren/folder")).unwrap();
    std::fs::write(folder.path().join("ink/writers/wren/who"), "{").unwrap();
    std::fs::write(folder.path().join("ink/layout"), r#"{"layout":1}"#).unwrap();
    std::fs::write(folder.path().join("ink/writers/heron"), "{}").unwrap();
    let done = server(&folder, &Running::WORDS).output().unwrap();
    let said = String::from_utf8(done.stderr).unwrap();
    assert!(
        !done.status.success()
            && said.contains("could not read ink/writers\n")
            && said.contains("ink/writers/heron")
            && !said.contains("ink is up"),
        "{said}"
    );
    let words = ["check", "--offline", "--domain=http://localhost", "--ssh.listen=127.0.0.1:0", "--disk.spare=0"];
    let done = server(&folder, &[&words[..], &["--http.listen=127.0.0.1:0"]].concat()).output().unwrap();
    let found = String::from_utf8(done.stdout).unwrap();
    assert!(!done.status.success() && found.contains("can be read as a writer") && found.contains("heron"), "{found}");
}
