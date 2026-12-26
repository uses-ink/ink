//! Who is answered when many ask at once, over connections of their own.

use std::pin::Pin;
use std::time::Duration;

use axum::body::Body;
use disk::{Boot, Pack, Squeeze};
use futures_util::FutureExt as _;
use http_body::Body as _;
use model::{Artifacts, Media, Route};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;

use super::Place;
use crate::web::hall::{Hall, Held};
use crate::web::readers::Readers;

/// A server that has room for so many readers, and one file that no system takes at once.
struct Open {
    place: Place,
    port: u16,
}

impl Open {
    /// Where one comes from who asks for more than they take, a /64 with neighbours beside it.
    const LINE: [&str; 3] = ["2001:db8:0:1::1", "2001:db8:0:2::1", "2001:db8:0:3::1"];

    async fn new(connections: usize) -> Self {
        let place = Place::new();
        let mut site = Artifacts::within(64 << 20);
        site.page(Route::home(), "<p>hi</p>".to_owned()).unwrap();
        site.put(Route::file("big.woff2"), Media::Woff2, vec![7; 32 << 20]).unwrap();
        let cheap = Squeeze { brotli: 1, gzip: 1 };
        let mut pack = Pack::open(place.layout.site(&"wren".parse().unwrap()), cheap, Boot::now()).unwrap();
        pack.take(site).unwrap();
        pack.settle(None).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (silence, parting) = (Duration::from_mins(1), Duration::ZERO);
        let hall = Hall { connections, silence, proxy: None, parting };
        tokio::spawn(std::sync::Arc::clone(&place.web).serve(listener, hall, std::future::pending()));
        Self { place, port }
    }

    /// Asks as a proxy does for a reader who is there, and gives the first of the answer.
    async fn ask(&self, from: &str, path: &str) -> (TcpStream, String) {
        let mut line = TcpStream::connect(("127.0.0.1", self.port)).await.unwrap();
        let ask = format!("GET {path} HTTP/1.1\r\nHost: wren.uses.ink\r\nX-Forwarded-For: {from}\r\n\r\n");
        line.write_all(ask.as_bytes()).await.unwrap();
        let mut start = [0; 12];
        line.read_exact(&mut start).await.unwrap();
        (line, String::from_utf8(start.to_vec()).unwrap())
    }
}

/// Whether all of the large file still comes to one who begins to take it.
async fn whole(line: TcpStream) -> bool {
    let mut left = line.take(32 << 20);
    let read = async move { tokio::io::copy(&mut left, &mut tokio::io::sink()).await };
    timeout(Duration::from_secs(9), read).await.unwrap().is_ok_and(|read| read == 32 << 20)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_that_takes_all_room_keeps_nobody_else_out() {
    let open = Open::new(3).await;
    let mut held = Vec::new();
    for from in Open::LINE {
        let (line, said) = open.ask(from, "/big.woff2").await;
        assert_eq!(said, "HTTP/1.1 200");
        held.push(line);
    }
    let (_, said) = open.ask(Open::LINE[0], "/").await;
    assert_eq!(said, "HTTP/1.1 503", "one more from where one is");
    let (_, said) = open.ask("192.0.2.1", "/").await;
    assert_eq!(said, "HTTP/1.1 200", "somebody else");
    let mut left = 0;
    for line in held {
        left += usize::from(whole(line).await);
    }
    assert_eq!(left, 2, "one of them made room, and no more than one");
    drop(open.place);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_reader_far_from_the_crowd_keeps_what_they_have_though_they_stood_still_longest() {
    let open = Open::new(5).await;
    // What stands before the server takes a large piece at once, and then nothing until its reader has most of it.
    let (mut slow, _) = open.ask("192.0.2.1", "/big.woff2").await;
    slow.read_exact(&mut vec![0; 2 << 20]).await.unwrap();
    let mut crowd = Vec::new();
    for _ in 0..4 {
        crowd.push(open.ask(Open::LINE[0], "/big.woff2").await);
    }
    for from in ["198.51.100.1", "203.0.113.1", "2a00:1450::1"] {
        assert_eq!(open.ask(from, "/").await.1, "HTTP/1.1 200", "{from}");
    }
    let mut left = slow.take((30 << 20) + 1);
    let read = async move { tokio::io::copy(&mut left, &mut tokio::io::sink()).await };
    let read = timeout(Duration::from_secs(9), read).await.unwrap();
    assert!(read.is_ok_and(|read| read > 30 << 20), "all of it, and the head");
}

#[tokio::test]
async fn no_more_than_a_piece_waits_for_who_takes_nothing() {
    let readers = Readers::new(1);
    let seat = readers.seat();
    let answer = seat.ask("192.0.2.1".parse::<std::net::IpAddr>().unwrap().into()).unwrap();
    let pieces = Body::from_stream(futures_util::stream::repeat_with(|| Ok::<_, std::io::Error>("piece")));
    let mut held = Held { body: pieces, answer };
    let mut next = || std::future::poll_fn(|cx| Pin::new(&mut held).poll_frame(cx)).now_or_never().is_some();
    assert_eq!([next(), next()], [true, false]);
    seat.sent();
    assert_eq!([next(), next()], [true, false], "the next once that is on its way");
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_asks_how_the_server_is_hears_it_when_there_is_no_room() {
    let open = Open::new(1).await;
    let (_held, _) = open.ask("192.0.2.1", "/big.woff2").await;
    assert_eq!(open.ask("192.0.2.1", "/").await.1, "HTTP/1.1 503");
    assert_eq!(open.ask("192.0.2.1", crate::Web::HEALTH).await.1, "HTTP/1.1 200");
}

#[tokio::test]
async fn a_connection_that_was_answered_takes_no_room() {
    let open = Open::new(1).await;
    let (_kept, first) = open.ask("192.0.2.1", "/").await;
    let (_, second) = open.ask("192.0.2.1", "/").await;
    assert_eq!([first, second], ["HTTP/1.1 200", "HTTP/1.1 200"]);
}
