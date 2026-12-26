use std::io::{Error, ErrorKind, Result};
use std::net::TcpStream;
use std::time::{Duration, Instant};

/// The moment by which all of one handshake is to be over.
pub struct Deadline {
    until: Instant,
    patience: Duration,
}

impl Deadline {
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn after(patience: Duration) -> Self {
        Self { until: Instant::now() + patience, patience }
    }

    /// What is left of it, which is something or an error.
    #[expect(clippy::disallowed_methods, reason = "this is the host that passes it in")]
    pub fn left(&self) -> Result<Duration> {
        let left = self.until.saturating_duration_since(Instant::now());
        if left.is_zero() { Err(self.over()) } else { Ok(left) }
    }

    /// Lets the next read or write take no longer than what is left.
    pub fn bound(&self, stream: &TcpStream) -> Result<()> {
        let left = self.left()?;
        stream.set_read_timeout(Some(left))?;
        stream.set_write_timeout(Some(left))
    }

    /// What a read or write failed with, in words for one that ran out of time.
    pub fn said(&self, error: Error) -> Error {
        if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) { self.over() } else { error }
    }

    fn over(&self) -> Error {
        let patience = self.patience.as_secs();
        Error::new(ErrorKind::TimedOut, format!("no whole answer within {patience} seconds"))
    }
}
