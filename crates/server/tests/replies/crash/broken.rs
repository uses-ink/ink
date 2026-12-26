//! Sites that are not to be shown as they are: broken ones, and those that a power cut left behind their folders.

use std::fs::{File, Permissions};
use std::io::Write as _;
use std::os::unix::fs::{FileExt as _, PermissionsExt as _};
use std::process::Command;

use crate::place::Place;
use crate::running::Running;
use crate::soon::soon;

#[test]
fn a_site_a_reader_finds_broken_is_built_again() {
    let place = Place::new();
    let running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"Hi.\n").unwrap();
    assert!(first.wait().unwrap().success());
    place.settled();
    let pack = File::options().write(true).open(place.at("ink/scratch/writers/wren/site/pack")).unwrap();
    pack.write_all_at(&[0xff; 96], 0).unwrap();
    let answer = running.read("/hi/");
    assert!(answer.starts_with("HTTP/1.1 503"), "{answer}");
    soon("it is broken still", || running.read("/hi/").starts_with("HTTP/1.1 200"));
    assert!(running.read("/hi/").contains("Hi."));
}

/// Sends a file, and waits until its site is safe on the disk.
fn sent(place: &Place, running: &Running, name: &str, text: &str) {
    let mut client = place.send(running, name);
    client.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    assert!(client.wait().unwrap().success());
    place.settled();
}

/// A server on what a power cut left: the site of before the system was started, and a folder that is due, of which `mark`
/// is said. Its builds wait at the gate.
fn cut(place: &Place, mark: &str) -> Running {
    // The site is the same after a build of the same folder, so only the name of the start in it is another.
    let path = place.at("ink/scratch/writers/wren/site/pack");
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
    let mut pack = std::fs::read(&path).unwrap();
    let (at, len) = (number(&pack, 0), number(&pack, 8));
    let list = String::from_utf8(pack[at..at + len].to_vec()).unwrap();
    let list = list.replace(boot.trim_end(), "00000000-0000-4000-8000-000000000000");
    pack.truncate(at);
    pack.extend(list.as_bytes());
    for head in [0, 48] {
        pack[head + 16..head + 48].copy_from_slice(model::Hash::of(list.as_bytes()).as_bytes());
    }
    std::fs::write(&path, pack).unwrap();
    std::fs::write(place.at("ink/scratch/due/wren"), mark).unwrap();
    assert!(Command::new("mkfifo").arg(place.at("gate")).status().unwrap().success());
    place.start()
}

fn number(bytes: &[u8], at: usize) -> usize {
    usize::try_from(u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())).unwrap()
}

#[test]
fn what_was_deleted_before_a_power_cut_is_never_read_again() {
    let place = Place::new();
    let running = place.start();
    sent(&place, &running, "hi.md", "Hi.\n");
    sent(&place, &running, "more.md", "More.\n");
    drop(running);
    std::fs::remove_file(place.at("ink/writers/wren/folder/hi.md")).unwrap();
    let running = cut(&place, "");
    let answer = running.read("/hi/");
    assert!(answer.starts_with("HTTP/1.1 503") && !answer.contains("Hi."), "{answer}");
    drop(running);
    std::fs::remove_file(place.at("gate")).unwrap();
    let running = place.start();
    soon("it is not built", || running.read("/hi/").starts_with("HTTP/1.1 404"));
}

#[test]
fn a_site_that_is_not_shown_is_tried_again_until_it_is_built() {
    let place = Place::new();
    let running = place.start();
    sent(&place, &running, "hi.md", "Hi.\n");
    drop(running);
    drop(cut(&place, ""));
    std::fs::remove_file(place.at("gate")).unwrap();
    let folder = place.at("ink/writers/wren/folder");
    let allow = |mode| std::fs::set_permissions(&folder, Permissions::from_mode(mode)).unwrap();
    allow(0o000);
    let mut running = place.start();
    running.hear("which is tried again");
    assert!(running.read("/hi/").starts_with("HTTP/1.1 503"));
    allow(0o700);
    soon("it is not built", || running.read("/hi/").starts_with("HTTP/1.1 200"));
}

#[test]
fn a_site_that_stood_through_a_refused_folder_is_there_from_the_start() {
    let place = Place::new();
    let running = place.start();
    sent(&place, &running, "hi.md", "Hi.\n");
    let mut client = place.send(&running, "_ink.toml");
    client.stdin.take().unwrap().write_all(b"no settings").unwrap();
    assert!(!client.wait().unwrap().success(), "it was built");
    let mark = || std::fs::read_to_string(place.at("ink/scratch/due/wren")).unwrap();
    soon("nobody knows that it stands", || !mark().is_empty());
    drop(running);
    let running = cut(&place, &mark());
    let answer = running.read("/hi/");
    assert!(answer.starts_with("HTTP/1.1 200") && answer.contains("Hi."), "{answer}");
}
