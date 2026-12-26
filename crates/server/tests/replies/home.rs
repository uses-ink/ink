//! What a start does for ink's own pages.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::time::Duration;

use ::home::{Here, Room};
use ink_server::{Layout, Program, Web};
use jiff::Timestamp;
use model::{Gate, Size};
use rustix::fs::{CWD, FileType, Mode, mknodat};

use crate::running::Running;

/// Starts a server in a folder, for writers who may have so many files; whether it made ink's own pages.
fn made(layout: &Layout, files: usize) -> bool {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let itself = Program::read(env!("CARGO_BIN_EXE_ink-server").into()).unwrap();
    let domain: model::Address = "http://localhost".parse().unwrap();
    let room = Room { file: Size(1 << 20), folder: Size(1 << 30), files, changes: 10 };
    let gate = Gate::new(&domain, 22);
    let print = "SHA256:x".to_owned();
    let here = Here { domain: domain.clone(), gate, github: false, domains: None, contact: None, print, room };
    let web = Web::new(layout.clone(), domain, || Timestamp::UNIX_EPOCH, std::num::NonZeroU32::MAX);
    runtime.block_on(web.furnish(&itself, &here, Duration::from_secs(60))).unwrap()
}

#[test]
fn the_pages_of_the_last_start_do_until_what_they_say_is_another() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(camino::Utf8Path::from_path(temp.path()).unwrap());
    assert_eq!([100, 100, 200].map(|files| made(&layout, files)), [true, false, true]);
}

#[test]
fn the_pages_of_the_last_start_are_made_again_when_they_are_gone() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(camino::Utf8Path::from_path(temp.path()).unwrap());
    assert!(made(&layout, 100));
    std::fs::remove_file(layout.home().join("pack")).unwrap();
    assert!(made(&layout, 100), "what they were made by outlived them");
}

#[test]
fn a_server_whose_own_site_cannot_be_built_says_so_and_serves_all_others() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(folder.path().join("ink/scratch")).unwrap();
    std::fs::write(folder.path().join("ink/scratch/home"), "not of ink").unwrap();
    let mut running = Running::start(&folder, &[]);
    let said = running.hear("own pages");
    assert!(said.contains("ERROR") && said.contains("ink/scratch/home"), "{said}");
    let failed = answer(ask(&running, "/"));
    assert!(failed.starts_with("HTTP/1.1 500"), "{failed}");
    let well = answer(ask(&running, Web::HEALTH));
    assert!(well.starts_with("HTTP/1.1 200") && well.contains("own pages could not be built"), "{well}");
    // What was in the way is gone, and nobody starts the server again.
    std::fs::remove_file(folder.path().join("ink/scratch/home")).unwrap();
    running.hear("own pages are new");
    assert!(answer(ask(&running, "/")).starts_with("HTTP/1.1 200"));
    assert!(answer(ask(&running, Web::HEALTH)).ends_with("ok\n"));
}

#[test]
fn who_waits_for_a_page_whose_builder_hangs_is_answered_after_the_limit() {
    let folder = tempfile::tempdir().unwrap();
    let _writing = writing(&folder);
    let mut running = Running::start(&folder, &["--build.time", "2s"]);
    let asked = ask(&running, "/");
    let said = running.hear("own pages");
    assert!(said.contains("ERROR") && said.contains("more than 2 seconds"), "{said}");
    let page = answer(asked);
    assert!(page.starts_with("HTTP/1.1 503") && page.contains("\r\nretry-after: 10\r\n"), "{page}");
}

#[test]
fn those_who_wait_for_a_page_leave_room_for_others() {
    let folder = tempfile::tempdir().unwrap();
    let writing = writing(&folder);
    // Half of the connections there may be, which is none of one.
    let running = Running::start(&folder, &["--build.time", "1h", "--http.connections", "1"]);
    assert!(answer(ask(&running, "/")).starts_with("HTTP/1.1 503"));
    assert!(answer(ask(&running, Web::HEALTH)).ends_with("ok\n"));
    // Who builds the pages outlives a server that is killed, and its log ends with the last of the two.
    drop(writing);
}

#[test]
fn a_site_is_read_while_a_start_looks_at_what_there_is() {
    let folder = tempfile::tempdir().unwrap();
    let names = folder.path().join("ink/names");
    std::fs::create_dir_all(&names).unwrap();
    std::fs::write(folder.path().join("ink/layout"), r#"{"layout":1}"#).unwrap();
    // Reading it ends when somebody writes to it, which nobody does.
    let mode = Mode::RUSR | Mode::WUSR;
    mknodat(CWD, names.join("blog.wren.test"), FileType::Fifo, mode, 0).unwrap();
    let running = Running::start(&folder, &[]);
    assert!(answer(ask(&running, Web::HEALTH)).ends_with("ok\n"));
}

/// The lock on the folder of ink's own pages: whoever builds them waits while this is there.
fn writing(folder: &tempfile::TempDir) -> File {
    let home = folder.path().join("ink/scratch/home");
    std::fs::create_dir_all(&home).unwrap();
    let writing = File::open(&home).unwrap();
    writing.lock().unwrap();
    writing
}

fn ask(running: &Running, path: &str) -> TcpStream {
    let mut web = TcpStream::connect(running.at("http")).unwrap();
    write!(web, "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").unwrap();
    web
}

fn answer(mut web: TcpStream) -> String {
    let mut answer = String::new();
    web.read_to_string(&mut answer).unwrap();
    answer
}
