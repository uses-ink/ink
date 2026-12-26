use std::time::Duration;

use exn::ResultExt;
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncWrite, AsyncWriteExt as _};
use tokio::time::{Instant, timeout, timeout_at};

use crate::error::{Error, Refusal, Result};

/// Passes a pack on, whose end only the one that reads it can tell.
#[derive(Debug, Clone, Copy)]
pub struct Pump {
    /// The longest wait for the next piece.
    pub wait: Duration,
    /// The longest a push may take, however steadily it comes.
    pub whole: Duration,
    /// When that is over.
    pub until: Instant,
}

impl Pump {
    /// Takes `left` bytes, then says that `limit` is reached.
    pub fn most(mut left: u64, limit: u64) -> impl FnMut(u64) -> Result<()> {
        move |bytes| {
            left = left.checked_sub(bytes).ok_or(Error::Refused(Refusal::Full { limit }))?;
            Ok(())
        }
    }

    /// Passes on what comes until the client says there is no more. Each piece goes past `admit` first, by its length.
    pub async fn pass(
        self,
        from: &mut (impl AsyncBufRead + Unpin),
        to: impl AsyncWrite + Unpin,
        admit: impl FnMut(u64) -> Result<()>,
    ) -> Result<()> {
        let slow = || Error::Refused(Refusal::Slow { seconds: self.whole.as_secs() });
        timeout_at(self.until, self.pieces(from, to, admit)).await.or_raise(slow)?
    }

    async fn pieces(
        self,
        from: &mut (impl AsyncBufRead + Unpin),
        to: impl AsyncWrite + Unpin,
        mut admit: impl FnMut(u64) -> Result<()>,
    ) -> Result<()> {
        let mut to = Some(to);
        loop {
            let piece = timeout(self.wait, from.fill_buf()).await.or_raise(|| Error::Gone)?.or_raise(|| Error::Gone)?;
            if piece.is_empty() {
                return Ok(());
            }
            let bytes = piece.len();
            admit(bytes as u64)?;
            if let Some(open) = &mut to {
                let passed = timeout(self.wait, open.write_all(piece)).await.or_raise(|| Error::Crash)?;
                // Once it has the whole pack it reads no more, and what comes after that is not for it.
                if passed.is_err() {
                    to = None;
                }
            }
            from.consume(bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::io::AsyncWriteExt as _;
    use tokio::time::{Instant, sleep};

    use super::Pump;
    use crate::error::{Error, Refusal};

    fn pump() -> Pump {
        let whole = Duration::from_secs(20);
        Pump { wait: Duration::from_secs(9), whole, until: Instant::now() + whole }
    }

    #[tokio::test]
    async fn no_more_is_passed_on_than_fits() {
        let pump = pump();
        let mut to = Vec::new();
        pump.pass(&mut &b"a pack"[..], &mut to, Pump::most(6, 9)).await.unwrap();
        assert_eq!(to, b"a pack");
        let full = pump.pass(&mut &b"a pack"[..], &mut to, Pump::most(5, 9)).await.unwrap_err();
        assert_eq!(*full, Error::Refused(Refusal::Full { limit: 9 }));
    }

    #[tokio::test]
    async fn every_piece_is_asked_for() {
        let mut asked = Vec::new();
        let admit = |bytes| {
            asked.push(bytes);
            if asked.len() < 3 { Ok(()) } else { Err(Error::Refused(Refusal::Short).into()) }
        };
        let mut from = tokio::io::BufReader::with_capacity(2, &b"a pack"[..]);
        let short = pump().pass(&mut from, tokio::io::sink(), admit).await.unwrap_err();
        assert_eq!(*short, Error::Refused(Refusal::Short));
        assert_eq!(asked, [2, 2, 2]);
    }

    #[tokio::test]
    async fn who_reads_no_more_is_no_reason_to_stop() {
        let pump = pump();
        let (to, from) = tokio::io::duplex(1);
        drop(from);
        pump.pass(&mut &b"a pack"[..], to, Pump::most(9, 9)).await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_that_stalls_is_given_up() {
        let pump = pump();
        let (_open, from) = tokio::io::duplex(1);
        let stalled =
            pump.pass(&mut tokio::io::BufReader::new(from), tokio::io::sink(), Pump::most(9, 9)).await.unwrap_err();
        assert_eq!(*stalled, Error::Gone);
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_that_trickles_is_given_up() {
        let (mut client, from) = tokio::io::duplex(1);
        let trickle = async move {
            while client.write_all(b"x").await.is_ok() {
                sleep(Duration::from_secs(8)).await;
            }
        };
        let mut from = tokio::io::BufReader::new(from);
        let pass = pump().pass(&mut from, tokio::io::sink(), Pump::most(9, 9));
        let slow = tokio::select! { passed = pass => passed.unwrap_err(), () = trickle => unreachable!() };
        assert_eq!(*slow, Error::Refused(Refusal::Slow { seconds: 20 }));
    }
}
