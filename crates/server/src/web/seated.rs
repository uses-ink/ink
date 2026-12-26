use std::io::{self, ErrorKind, IoSlice};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::serve::Listener;
use socket2::SockRef;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio_io_timeout::TimeoutWriter;

use super::readers::{Readers, Seat};

/// A listener that gives each connection a seat.
pub struct Seats {
    listener: TcpListener,
    readers: Arc<Readers>,
    silence: Duration,
}

/// A connection, and its seat for as long as it lasts.
pub struct Seated {
    /// It fails once a reader has taken nothing of what is there for them for too long.
    stream: Pin<Box<TimeoutWriter<TcpStream>>>,
    seat: Arc<Seat>,
    /// Whether the reader has yet to take what was sent last.
    behind: bool,
}

impl Seats {
    /// The most bytes of an answer that wait in the system for the reader to take what went before. That a reader takes
    /// something is seen once half of it has gone; in the megabytes the system would keep, a slow one looks like one who
    /// takes nothing.
    const AHEAD: u32 = 64 << 10;

    /// The connections of `readers` on `listener`, where one may take nothing for as long as `silence`.
    pub const fn new(listener: TcpListener, readers: Arc<Readers>, silence: Duration) -> Self {
        Self { listener, readers, silence }
    }

    fn ready(stream: &TcpStream) -> io::Result<()> {
        // Else a page on a connection that was used before waits 40 ms for the reader's system to confirm the last one.
        stream.set_nodelay(true)?;
        SockRef::from(stream).set_tcp_notsent_lowat(Self::AHEAD)
    }
}

impl Listener for Seats {
    type Io = Seated;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Seated, SocketAddr) {
        // This one tries again when the system is out of files.
        let (stream, address) = Listener::accept(&mut self.listener).await;
        if let Err(error) = Self::ready(&stream) {
            tracing::debug!(%error, "a connection will be slow");
        }
        let mut stream = TimeoutWriter::new(stream);
        stream.set_timeout(Some(self.silence));
        (Seated { stream: Box::pin(stream), seat: Arc::new(self.readers.seat()), behind: false }, address)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }
}

impl Seated {
    /// Its room among those open.
    pub const fn seat(&self) -> &Arc<Seat> {
        &self.seat
    }

    /// What came of a try to move something: it is noted that something did, and whoever waits hears when the seat is
    /// another's.
    fn tried<T>(&self, tried: Poll<io::Result<T>>, cx: &Context<'_>) -> Poll<io::Result<T>> {
        if tried.is_ready() {
            self.seat.moved();
            return tried;
        }
        ready!(self.seat.poll_gone(cx));
        Poll::Ready(Err(ErrorKind::ConnectionAborted.into()))
    }

    fn wrote(&mut self, tried: Poll<io::Result<usize>>, cx: &Context<'_>) -> Poll<io::Result<usize>> {
        self.behind = !matches!(tried, Poll::Ready(Ok(_)));
        self.tried(tried, cx)
    }
}

impl Drop for Seated {
    fn drop(&mut self) {
        // The system would go on for minutes offering what is left to someone who does not take it.
        if self.behind
            && let Err(error) = SockRef::from(self.stream.get_ref()).set_linger(Some(Duration::ZERO))
        {
            tracing::debug!(%error, "what a reader did not take stays for a while");
        }
    }
}

impl AsyncRead for Seated {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let tried = self.stream.as_mut().poll_read(cx, buf);
        self.tried(tried, cx)
    }
}

impl AsyncWrite for Seated {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let tried = self.stream.as_mut().poll_write(cx, buf);
        self.wrote(tried, cx)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let tried = self.stream.as_mut().poll_write_vectored(cx, bufs);
        self.wrote(tried, cx)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.stream.as_mut().poll_flush(cx))?;
        self.seat.sent();
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.stream.as_mut().poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::serve::Listener as _;
    use tokio::io::{AsyncReadExt as _, AsyncWrite as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::time::timeout;

    use super::{Readers, Seated, Seats};

    const PIECE: [u8; 4096] = [b'a'; 4096];

    /// So many connections to a server that has room for `most`: each the end of a reader and that of the server.
    async fn read<const N: usize>(most: usize, silence: Duration) -> [(TcpStream, Seated); N] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut seats = Seats::new(listener, Readers::new(most), silence);
        let mut open = Vec::new();
        for _ in 0..N {
            let (reader, (seated, _)) = tokio::join!(TcpStream::connect(address), seats.accept());
            open.push((reader.unwrap(), seated));
            // The clock that tells who stood still longer counts in milliseconds.
            tokio::time::sleep(Duration::from_millis(3)).await;
        }
        open.try_into().ok().unwrap()
    }

    /// Writes until nothing more goes, and says why.
    async fn fill(seated: &mut Seated) -> std::io::ErrorKind {
        loop {
            if let Err(error) = seated.write_all(&PIECE).await {
                return error.kind();
            }
        }
    }

    #[tokio::test]
    async fn a_page_leaves_at_once_and_in_one_piece() {
        let [(_reader, seated)] = read(1, Duration::from_secs(9)).await;
        assert!(seated.stream.get_ref().nodelay().unwrap());
        assert!(seated.is_write_vectored());
    }

    #[tokio::test]
    async fn who_takes_nothing_is_let_go_and_who_takes_a_little_is_not() {
        let silence = Duration::from_millis(300);
        let [(_still, mut to_still), (mut slow, mut to_slow)] = read(9, silence).await;
        assert_eq!(fill(&mut to_still).await, std::io::ErrorKind::TimedOut);
        let some = async {
            let mut taken = vec![0; Seats::AHEAD as usize];
            // Far longer than anyone may take nothing.
            for _ in 0..30 {
                slow.read_exact(&mut taken).await.unwrap();
                tokio::time::sleep(silence / 10).await;
            }
        };
        tokio::select! { () = some => {} why = fill(&mut to_slow) => panic!("{why}") }
    }

    #[tokio::test]
    async fn whoever_stood_still_longest_makes_room_for_who_comes() {
        let [(mut one, mut to_one), (_two, mut to_two), (_, _three)] = read(2, Duration::from_secs(9)).await;
        assert_eq!(to_one.read_u8().await.unwrap_err().kind(), std::io::ErrorKind::ConnectionAborted);
        drop(to_one);
        assert_eq!(one.read(&mut [0]).await.unwrap(), 0);
        assert!(timeout(Duration::from_millis(20), to_two.read_u8()).await.is_err(), "there is room for this one");
    }
}
