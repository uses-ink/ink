//! That what a reader searches for is theirs.

use std::io::Write as _;

use super::send;
use crate::place::Place;
use crate::running::Running;
use crate::server;

#[test]
fn what_someone_searches_for_is_in_no_line_of_the_log() {
    let place = Place::new();
    let mut server = server(&place.0, &[&Running::WORDS[..], &["--search.wait", "1ms"]].concat());
    server.env("INK_LOG", "trace,ink_server::command=trace");
    let mut running = Running::of(server);
    send(&place, &running);
    let ask = |reader: u8| {
        let mut web = std::net::TcpStream::connect(running.at("http")).unwrap();
        let asked = "GET /search/?q=tandemword HTTP/1.1\r\nHost: wren.localhost";
        write!(web, "{asked}\r\nX-Forwarded-For: 192.0.2.{reader}\r\nConnection: close\r\n\r\n").unwrap();
        web
    };
    let answers = (0..20).map(ask).collect::<Vec<_>>().into_iter().map(|web| std::io::read_to_string(web).unwrap());
    let answers: Vec<String> = answers.collect();
    for status in ["200", "503"] {
        assert!(
            answers.iter().any(|answer| answer.starts_with(&format!("HTTP/1.1 {status}"))),
            "{status}: {answers:?}"
        );
    }
    let said = running.rest();
    assert!(said.iter().any(|line| line.contains("/search/")), "{said:?}");
    let told = |line: &&String| line.contains("tandemword") || line.contains("192.0.2.");
    assert_eq!(said.iter().find(told), None);
}
