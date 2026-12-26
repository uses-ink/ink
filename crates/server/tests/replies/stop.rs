//! What readers meet of a server that is told to stop.

use std::io::{Read as _, Write as _};
use std::net::TcpStream;

use rustix::process::{Pid, Signal, kill_process};

use crate::place::Place;
use crate::soon::soon;

#[test]
fn a_site_is_served_while_a_writer_is_still_sending() {
    let place = Place::new();
    let mut running = place.start();
    let mut first = place.send(&running, "hi.md");
    first.stdin.take().unwrap().write_all(b"The first.\n").unwrap();
    assert!(first.wait().unwrap().success());
    let mut slow = place.send(&running, "slow.md");
    let mut more = slow.stdin.take().unwrap();
    more.write_all(b"Not all of").unwrap();
    // Until its bytes are here: the server takes a connection that was not yet made for none.
    let uploads = place.at("ink/scratch/writers/wren/uploads");
    soon("nothing came in", || std::fs::read_dir(&uploads).unwrap().count() > 0);
    kill_process(Pid::from_child(&running.child), Signal::TERM).unwrap();
    running.hear("stopping");
    let mut web = TcpStream::connect(running.at("http")).unwrap();
    web.write_all(b"GET /hi/ HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n").unwrap();
    let mut answer = String::new();
    web.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 200") && answer.contains("The first."), "{answer}");
    more.write_all(b" it, and now it is.\n").unwrap();
    drop(more);
    assert!(slow.wait().unwrap().success());
    assert!(running.child.wait().unwrap().success());
}
