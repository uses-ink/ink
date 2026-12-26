use std::process::ExitStatus;
use std::time::Duration;

use camino::Utf8PathBuf;
use exn::{OptionExt, ResultExt};
use jiff::Timestamp;
use model::{Answer, Blame, Filed, Filing, Order, Sole, Visible, Wants};
use procfs::process::Process;
use rustix::process::{Pid, Resource, Rlimit, prlimit};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use super::worker::Worker;
use crate::error::Error;

/// A program at work for one writer: it builds their folder as often as it is asked, and nobody else's.
#[derive(Debug)]
pub struct Hand {
    child: Child,
    /// It ends once this is closed.
    to: ChildStdin,
    from: BufReader<ChildStdout>,
    /// All it says beside its answers, which is why it ended when it did so by itself.
    said: JoinHandle<std::io::Result<String>>,
    program: Utf8PathBuf,
    /// The most time it may take for one answer.
    time: Duration,
    /// The most bytes of one answer.
    most: u64,
    /// The most memory it may ever be given.
    memory: u64,
    /// Whether it can do another build after one.
    pub lasting: bool,
}

/// How a build went.
#[derive(Debug)]
pub struct Done {
    /// Its report.
    pub report: String,
    /// Whether the site was built; if not, the report says what in the folder prevented it.
    pub live: bool,
    /// The one file it was about, if it was one.
    pub sole: Option<Sole>,
    /// What became of each file, when that was asked for.
    pub files: Filing,
    /// When the next post that waits is due.
    pub next: Option<Timestamp>,
    /// The pictures that wait for their smaller copies.
    pub wants: Wants,
}

impl Done {
    /// What an answer to an order of `now` says of its build.
    ///
    /// # Errors
    /// When it is not the answer of a build.
    pub(super) fn of(answer: Answer, now: Timestamp) -> exn::Result<Self, Error> {
        match answer {
            Answer::Live { report, sole, files, next, wants } => {
                // One that names a day that is past would be built again at once, and before all others.
                let next = next.filter(|next| *next > now);
                Ok(Self { report, live: true, sole, files, next, wants })
            }
            Answer::Refused { report, files } => {
                let wants = Wants::default();
                Ok(Self { report, live: false, sole: None, files, next: None, wants })
            }
            Answer::Full => Err(Error::Full.into()),
            Answer::Settled { .. } => Err(Error::Crash.into()),
        }
    }
}

/// How much memory a hand takes, in bytes.
#[derive(Debug, Clone, Copy)]
pub struct Usage {
    /// The most it took so far.
    pub peak: u64,
    /// What it holds.
    pub now: u64,
}

/// How what is left to do after a build went.
#[derive(Debug)]
pub struct Settled {
    /// Whether the site is safe on the disk.
    pub safe: bool,
    /// Whether something was left undone for want of room.
    pub short: bool,
    /// What went wrong.
    pub trouble: Option<String>,
}

impl Hand {
    /// How long one that is told to end may take to.
    const PARTING: Duration = Duration::from_secs(1);
    /// What an answer has beside its report: most of it are the titles of the cards that wait.
    const REST: u64 = 1 << 20;
    /// The most of what one that crashed said that the log takes.
    const LOGGED: usize = 500;

    /// Takes on a program that was started, and that says what `worker` allows.
    pub(super) fn new(mut child: Child, worker: &Worker, lasting: bool) -> exn::Result<Self, Error> {
        let failed = || Error::Worker { program: worker.program.clone() };
        let to = child.stdin.take().ok_or_raise(failed)?;
        let from = BufReader::new(child.stdout.take().ok_or_raise(failed)?);
        let mut stderr = child.stderr.take().ok_or_raise(failed)?;
        let first = worker.report;
        let said = tokio::spawn(async move {
            let mut said = Vec::new();
            (&mut stderr).take(first).read_to_end(&mut said).await?;
            // Read to its end, or it would wait forever to be heard.
            tokio::io::copy(&mut stderr, &mut tokio::io::sink()).await?;
            Ok(String::from_utf8_lossy(&said).into_owned())
        });
        // JSON writes one byte of the report as six at most; what is filed of the files is bounded as it is written.
        let most =
            worker.report.saturating_mul(6).saturating_add(Filed::room(worker.report)).saturating_add(Self::REST);
        Ok(Self {
            child,
            to,
            from,
            said,
            program: worker.program.clone(),
            time: worker.time,
            most,
            memory: worker.memory,
            lasting,
        })
    }

    /// Builds the folder as it is now.
    ///
    /// # Errors
    /// When the build could not run, or failed for a reason that is not in the folder. It is of no more use then.
    pub async fn build(&mut self, order: &Order) -> exn::Result<Done, Error> {
        let mut line = serde_json::to_vec(order).or_raise(|| Error::Worker { program: self.program.clone() })?;
        line.push(b'\n');
        // One that ended takes nothing more; what it said then tells why.
        let Ok(_) = timeout(self.time, self.to.write_all(&line)).await else {
            exn::bail!(Error::Slow { limit: self.time })
        };
        Done::of(self.hear().await?, order.now)
    }

    /// Waits until it has done what is left to do after a build, and is ready for another.
    ///
    /// # Errors
    /// When it ended instead. It is of no more use then.
    pub async fn settled(&mut self) -> exn::Result<Settled, Error> {
        match self.hear().await? {
            Answer::Settled { safe, short, trouble } => Ok(Settled { safe, short, trouble }),
            Answer::Full => Err(Error::Full.into()),
            _ => Err(Error::Crash.into()),
        }
    }

    /// How much memory it takes; `None` when it ended, or the system does not say.
    pub fn usage(&self) -> Option<Usage> {
        let id = i32::try_from(self.child.id()?).ok()?;
        let status = Process::new(id).and_then(|process| process.status());
        let status = status.map_err(|error| tracing::warn!(%error, "what a build takes is not known"));
        let status = status.ok()?;
        // The system counts in KiB. The limit is on what it may write to, whether it did or not.
        let (peak, now) = (status.vmhwm? * 1024, status.vmdata? * 1024);
        Some(Usage { peak: peak.max(now), now })
    }

    /// Lets it take so much memory from now on. Whether that was done.
    pub fn limit(&self, bytes: u64) -> bool {
        let id = self.child.id().and_then(|id| i32::try_from(id).ok()).and_then(Pid::from_raw);
        let limit = Rlimit { current: Some(bytes.min(self.memory)), maximum: Some(self.memory) };
        let done = id.is_some_and(|id| prlimit(Some(id), Resource::Data, limit).is_ok());
        if !done {
            tracing::warn!("a build that was ready is gone");
        }
        done
    }

    /// Ends it, and waits until all it took is given back.
    pub async fn end(self) {
        let Self { mut child, to, .. } = self;
        drop(to);
        if timeout(Self::PARTING, child.wait()).await.is_err()
            && let Err(error) = child.kill().await
        {
            tracing::warn!(%error, "a build does not end");
        }
    }

    /// Lets one that does a single build end, and gives back what it said beside its answers, if that is known.
    pub async fn said(self) -> String {
        let Self { mut child, to, said, .. } = self;
        drop(to);
        let ended = timeout(Self::PARTING, async { (child.wait().await, said.await) }).await;
        let said = ended.ok().and_then(|(_, said)| said.ok()?.ok());
        said.unwrap_or_default().trim_end().to_owned()
    }

    async fn hear(&mut self) -> exn::Result<Answer, Error> {
        let mut line = Vec::new();
        let mut from = (&mut self.from).take(self.most);
        let Ok(read) = timeout(self.time, from.read_until(b'\n', &mut line)).await else {
            exn::bail!(Error::Slow { limit: self.time })
        };
        read.or_raise(|| Error::Worker { program: self.program.clone() })?;
        if line.is_empty() {
            return Err(self.ended().await);
        }
        serde_json::from_slice(&line).or_raise(|| Error::Crash)
    }

    /// Why it ended.
    async fn ended(&mut self) -> exn::Exn<Error> {
        let ended = async { (self.child.wait().await, (&mut self.said).await) };
        match timeout(self.time, ended).await {
            Ok((Ok(status), Ok(Ok(said)))) => Self::why(status, &said).into(),
            Ok((status, said)) => {
                let (status, said) = (status.err(), said.map(Result::err));
                tracing::warn!(?status, ?said, "nobody could learn how a build ended");
                Error::Crash.into()
            }
            Err(late) => {
                tracing::warn!(%late, "a build stopped answering and did not end");
                Error::Crash.into()
            }
        }
    }

    /// The exit codes `ink --help` lists; one that was killed or gave up has none of them.
    fn why(status: ExitStatus, said: &str) -> Error {
        if status.code().and_then(Blame::read).is_some() {
            return Error::Build { says: said.trim_end().to_owned() };
        }
        // A builder says nothing of what was sent when it gives up: a panic names its place alone.
        let said = &said[..said.floor_char_boundary(Self::LOGGED)];
        tracing::warn!(%status, said = %Visible::line(said.trim_end()), "a build crashed");
        Error::Crash
    }
}
