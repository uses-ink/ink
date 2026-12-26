//! A site that a reader finds broken is built again, with nothing sent and no server started.

use std::fs::File;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::os::unix::fs::FileExt as _;

use crate::place::Place;
use crate::running::Running;
use crate::soon::soon;

/// All a server answers to who asks for the page at `/hi/` of wren.
fn read(running: &Running) -> String {
    let mut web = TcpStream::connect(running.at("http")).unwrap();
    write!(web, "GET /hi/ HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut answer = String::new();
    web.read_to_string(&mut answer).unwrap();
    answer
}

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
    let answer = read(&running);
    assert!(answer.starts_with("HTTP/1.1 503"), "{answer}");
    soon("it is broken still", || read(&running).starts_with("HTTP/1.1 200"));
    assert!(read(&running).contains("Hi."));
}
