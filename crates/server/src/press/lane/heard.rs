use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::Instant;
use tokio_util::sync::{CancellationToken, WaitForCancellationFutureOwned};

/// How long an upload has heard nothing of its client.
#[derive(Debug)]
pub struct Pulse {
    state: Mutex<State>,
    /// Cancelled once it is to end.
    cut: CancellationToken,
}

#[derive(Debug)]
struct State {
    /// When something last came or went.
    last: Instant,
    /// Whether the client is waited for to send.
    sends: bool,
    /// Whether it is waited for to take.
    takes: bool,
}

/// A way to or from a client.
#[derive(Debug, Clone, Copy)]
enum Way {
    From,
    To,
}

impl Pulse {
    pub(super) fn new() -> Self {
        let state = State { last: Instant::now(), sends: false, takes: false };
        Self { state: Mutex::new(state), cut: CancellationToken::new() }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Since when the client is waited for in vain; `None` when it is not.
    pub(super) fn silent_since(&self) -> Option<Instant> {
        let state = self.state();
        (state.sends || state.takes).then_some(state.last)
    }

    pub(super) fn rest(&self) {
        let mut state = self.state();
        (state.sends, state.takes) = (false, false);
    }

    pub(super) fn cut(&self) {
        self.cut.cancel();
    }

    pub(super) fn is_cut(&self) -> bool {
        self.cut.is_cancelled()
    }

    fn polled(&self, way: Way, pending: bool) {
        let mut guard = self.state();
        let state = &mut *guard;
        let (waits, other) = match way {
            Way::From => (&mut state.sends, state.takes),
            Way::To => (&mut state.takes, state.sends),
        };
        let began = pending && !*waits;
        *waits = pending;
        // Silence begins when the client is first waited for, not when it last said something.
        if !pending || (began && !other) {
            state.last = Instant::now();
        }
    }
}

/// A way to or from a client, which tells a [`Pulse`] how it goes.
#[derive(Debug)]
pub struct Heard<T> {
    io: T,
    pulse: Arc<Pulse>,
    cut: Pin<Box<WaitForCancellationFutureOwned>>,
}

impl<T> Heard<T> {
    pub(super) fn new(io: T, pulse: Arc<Pulse>) -> Self {
        let cut = Box::pin(pulse.cut.clone().cancelled_owned());
        Self { io, pulse, cut }
    }

    /// Does `poll`, unless it was cut.
    fn poll<R>(
        &mut self,
        way: Way,
        cx: &mut Context<'_>,
        poll: impl FnOnce(Pin<&mut T>, &mut Context<'_>) -> Poll<io::Result<R>>,
    ) -> Poll<io::Result<R>>
    where
        T: Unpin,
    {
        if self.cut.as_mut().poll(cx).is_ready() {
            let why = "a newer upload took over";
            return Poll::Ready(Err(io::Error::new(io::ErrorKind::ConnectionAborted, why)));
        }
        let done = poll(Pin::new(&mut self.io), cx);
        self.pulse.polled(way, done.is_pending());
        done
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for Heard<T> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        self.poll(Way::From, cx, |io, cx| io.poll_read(cx, buf))
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Heard<T> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        self.poll(Way::To, cx, |io, cx| io.poll_write(cx, buf))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.poll(Way::To, cx, AsyncWrite::poll_flush)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.poll(Way::To, cx, AsyncWrite::poll_shutdown)
    }
}
