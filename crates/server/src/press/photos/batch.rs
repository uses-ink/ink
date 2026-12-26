use std::num::NonZeroUsize;
use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;

use exn::{OptionExt, ResultExt};
use model::{Batch, Blame};
use rustix::process::Signal;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::process::Child;
use tokio::time::{Instant, sleep_until, timeout_at};

use crate::error::Error;
use crate::press::{Desk, Press};

/// How the program that shrinks pictures ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ended {
    /// All of them are done.
    Done,
    /// One of them broke it.
    Broke,
    /// It took too long, or the system had no memory for it: that says nothing of the pictures.
    Late,
    /// It was told to, for nobody wants them any more.
    Stopped,
    /// The time for all pictures of an upload is over: that says nothing of these.
    Over,
}

impl Press {
    /// Has a batch done with so much memory, once that is there, on so many threads, by the `end` of the time for them all.
    ///
    /// # Errors
    /// When it could not, for a reason that is not in the pictures.
    pub(super) async fn batch(
        &self,
        desk: &Desk,
        batch: &Batch,
        memory: u64,
        threads: NonZeroUsize,
        end: Instant,
    ) -> exn::Result<Ended, Error> {
        let stop = &desk.photos.stop;
        let failed = || Error::Worker { program: self.worker.program.clone() };
        // Before the memory, which builds wait for too.
        let cores = self.cores.acquire_many(u32::try_from(threads.get()).unwrap_or(u32::MAX));
        let _cores = tokio::select! {
            biased;
            () = stop.cancelled() => return Ok(Ended::Stopped),
            cores = cores => cores.or_raise(|| Error::Crash)?,
        };
        let lease = tokio::select! {
            biased;
            () = stop.cancelled() => return Ok(Ended::Stopped),
            () = sleep_until(end) => return Ok(Ended::Over),
            lease = self.bench.lend(memory) => lease.ok_or_raise(|| Error::Crash)?,
        };
        let memory = lease.bytes().min(self.worker.memory);
        let mut child = self.worker.shrink(&self.job(desk)?, memory, threads).spawn().or_raise(failed)?;
        let mut line = serde_json::to_vec(batch).or_raise(failed)?;
        line.push(b'\n');
        let late = Instant::now() + self.worker.time;
        let ended = tokio::select! {
            ended = timeout_at(late.min(end), self.heard(&mut child, &line)) => {
                ended.unwrap_or(Ok(if late < end { Ended::Late } else { Ended::Over }))
            }
            () = stop.cancelled() => Ok(Ended::Stopped),
        };
        // It is gone before its memory is lent to another, and before its folders are deleted.
        child.kill().await.or_raise(failed)?;
        drop(lease);
        ended
    }

    /// Has it do what the line says, and waits until it ended.
    async fn heard(&self, child: &mut Child, line: &[u8]) -> exn::Result<Ended, Error> {
        let failed = || Error::Worker { program: self.worker.program.clone() };
        // Open until it is done: it ends when this is closed.
        let mut to = child.stdin.take().ok_or_raise(failed)?;
        let mut stderr = child.stderr.take().ok_or_raise(failed)?;
        // One that ended takes nothing more; what it said then tells why.
        let _ = to.write_all(line).await;
        let mut said = Vec::new();
        (&mut stderr).take(self.worker.report).read_to_end(&mut said).await.or_raise(failed)?;
        tokio::io::copy(&mut stderr, &mut tokio::io::sink()).await.or_raise(failed)?;
        Self::ended(child.wait().await.or_raise(failed)?, &said)
    }

    fn ended(status: ExitStatus, said: &[u8]) -> exn::Result<Ended, Error> {
        if status.success() {
            return Ok(Ended::Done);
        }
        if status.code().and_then(Blame::read).is_some() {
            exn::bail!(Error::Build { says: String::from_utf8_lossy(said).trim_end().to_owned() });
        }
        tracing::warn!(%status, said = said.len(), "pictures broke what shrinks them");
        // Nothing but the system, or its host, ends it so.
        Ok(if status.signal() == Some(Signal::KILL.as_raw()) { Ended::Late } else { Ended::Broke })
    }
}
