//! The lines of a network: only so many at once, and none that takes forever to ask.

use axum::Router;
use axum::serve::Listener;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

/// What a line may hold before its head is read, 16 KiB: a phone's request is far less, cookies of other servers at
/// the same address and all.
const HEAD: usize = 1 << 14;

/// Half of the 1024 files a terminal usually gives. More serves no neighbour, and lets strangers hold more memory.
const MOST: usize = 512;

/// How many lines there may be at once.
pub fn most() -> usize {
    #[cfg(unix)]
    let files = rustix::process::getrlimit(rustix::process::Resource::Nofile).current;
    #[cfg(not(unix))]
    let files = None::<u64>;
    share(files)
}

/// Half of the files this program may open, so that strangers who hold lines open leave the builds theirs.
fn share(files: Option<u64>) -> usize {
    files.and_then(|files| usize::try_from(files / 2).ok()).map_or(MOST, |half| half.min(MOST))
}

/// Answers who connects with `app`, at most `most` at once; others wait for a line to end. A request whose head has
/// not come in the time hyper gives one ends its line, which `axum::serve` sets no clock for.
pub async fn serve(mut listener: TcpListener, app: Router, most: usize) {
    let free = Arc::new(Semaphore::new(most));
    // The semaphore is never closed.
    while let Ok(seat) = Arc::clone(&free).acquire_owned().await {
        // This one tries again when the system is out of files.
        let (stream, _) = Listener::accept(&mut listener).await;
        // One the system refuses it is only slow.
        let _ = stream.set_nodelay(true);
        let answers = TowerToHyperService::new(app.clone());
        tokio::spawn(async move {
            let mut lines = http1::Builder::new();
            lines.timer(TokioTimer::new()).max_buf_size(HEAD);
            let line = lines.serve_connection(TokioIo::new(stream), answers);
            // How a reader's line ends is nothing to tell the writer.
            drop(line.await);
            drop(seat);
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::Router;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;

    async fn preview(most: usize) -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(super::serve(listener, Router::new(), most));
        address
    }

    async fn answer(line: &mut TcpStream) -> String {
        let mut answer = String::new();
        line.read_to_string(&mut answer).await.unwrap();
        answer
    }

    #[test]
    fn a_high_limit_of_files_does_not_raise_the_most_lines() {
        assert_eq!(super::share(Some(1 << 20)), 512);
        assert_eq!(super::share(None), 512);
        assert_eq!(super::share(Some(256)), 128);
    }

    #[tokio::test(start_paused = true)]
    async fn a_head_larger_than_a_line_may_hold_ends_the_line() {
        let mut line = TcpStream::connect(preview(1).await).await.unwrap();
        let mut head = b"GET / HTTP/1.1\r\nX: ".to_vec();
        head.resize(super::HEAD, b'x');
        line.write_all(&head).await.unwrap();
        let said = answer(&mut line).await;
        assert!(said.starts_with("HTTP/1.1 431"), "{said:?}");
    }

    // The clock is the test's own: it jumps on whenever all wait.
    #[tokio::test(start_paused = true)]
    async fn half_a_request_does_not_hold_its_line_for_good() {
        let mut line = TcpStream::connect(preview(1).await).await.unwrap();
        line.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
        let ended = timeout(Duration::from_secs(3600), answer(&mut line)).await;
        assert!(ended.is_ok(), "the line is still open");
    }

    #[tokio::test(start_paused = true)]
    async fn past_the_most_lines_the_next_waits_for_one_to_end() {
        let address = preview(1).await;
        let first = TcpStream::connect(address).await.unwrap();
        let mut next = TcpStream::connect(address).await.unwrap();
        next.write_all(b"GET / HTTP/1.1\r\nConnection: close\r\n\r\n").await.unwrap();
        let mut start = [0];
        assert!(timeout(Duration::from_secs(5), next.read(&mut start)).await.is_err(), "answered beside the first");
        drop(first);
        assert!(answer(&mut next).await.contains("404"));
    }
}
