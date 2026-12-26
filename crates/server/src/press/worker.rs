use std::num::NonZeroUsize;
use std::process::Stdio;
use std::time::Duration;

use camino::{Utf8Path, Utf8PathBuf};
use disk::{Inbox, Room};
use exn::{OptionExt, ResultExt};
use gix_hash::ObjectId;
use jiff::Timestamp;
use model::{Address, Confine, Order, Secret};
use tokio::process::Command;

use super::Tell;
use super::hand::{Done, Hand};
use super::made::Made;
use crate::error::Error;

/// The program that builds sites, in a process for each writer: what a hostile folder makes it do reaches no other's.
#[derive(Debug, Clone)]
pub struct Worker {
    /// The program: the server's own, or an `ink`.
    pub program: Utf8PathBuf,
    /// The most bytes of memory one may ever take.
    pub memory: u64,
    /// The most time it may take.
    pub time: Duration,
    /// How many threads a build may use.
    pub threads: NonZeroUsize,
    /// How many pictures of one writer are shrunk at once, each on a thread that gives way to all else.
    pub shrinks: NonZeroUsize,
    /// The most bytes a finished site may hold.
    pub output: u64,
    /// How it is kept from every file and connection that is not its own.
    pub confine: Confine,
    /// The most bytes it may keep of pictures for a writer.
    pub cache: u64,
    /// The most bytes of its report a writer is sent.
    pub report: u64,
    /// The largest folder, in bytes, whose files it holds on to for the next build.
    pub remember: u64,
    /// Whether pages without a picture get a card with their title.
    pub cards: bool,
    /// What tells it the time.
    pub clock: fn() -> Timestamp,
}

/// One folder to build.
#[derive(Debug)]
pub struct Job {
    /// What all of the others are in. A report names them from here: a writer has no use for the rest.
    pub root: Utf8PathBuf,
    /// What titles the site when its settings do not: whose it is.
    pub name: String,
    pub folder: Utf8PathBuf,
    pub site: Utf8PathBuf,
    pub cache: Utf8PathBuf,
    pub address: Address,
    /// Where the server itself is, which the site leads to.
    pub ink: Address,
    pub room: Room,
    /// The most notes a report shows.
    pub notes: usize,
}

impl Job {
    /// One of its folders, from the one all are in.
    fn within<'a>(&'a self, path: &'a Utf8Path) -> &'a Utf8Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }
}

impl Worker {
    /// Starts it for one folder, with so much memory. Its sites say what they were `made` by. With `lasting`, it holds on to what it read and drew, for the next build.
    ///
    /// # Errors
    /// When it does not run.
    pub fn start(&self, job: &Job, made: Option<Made>, memory: u64, lasting: bool) -> exn::Result<Hand, Error> {
        let child = self.build(job, made, memory, lasting).spawn();
        Hand::new(child.or_raise(|| Error::Worker { program: self.program.clone() })?, self, lasting)
    }

    /// What it is asked for: a build of the folder as it is now.
    #[must_use]
    pub fn order(&self, tell: Tell, secret: Option<Secret>) -> Order {
        Order {
            now: (self.clock)(),
            whole: tell.whole,
            again: false,
            after: None,
            front: None,
            secret,
            colour: tell.colour,
        }
    }

    /// Builds an empty folder, to find out before a writer does whether anything can be built here, and gives back what the
    /// program had to say beside that: what it lacks to be confined.
    ///
    /// # Errors
    /// When it cannot.
    pub async fn prove(&self, address: Address) -> exn::Result<String, Error> {
        let failed = || Error::Worker { program: self.program.clone() };
        // Said of the folder, or a system without one is told that the program does not run.
        let scratch = || Error::Keep { path: Utf8PathBuf::from(std::env::temp_dir().to_string_lossy().into_owned()) };
        let temp = tempfile::tempdir().or_raise(scratch)?;
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).ok().ok_or_raise(failed);
        let job = Job {
            root: at("")?,
            name: String::new(),
            folder: at("folder")?,
            site: at("site")?,
            cache: at("cache")?,
            ink: address.clone(),
            address,
            room: Room { files: 1, file_bytes: 1, total_bytes: 1, changes: std::num::NonZeroUsize::MIN, spare: 0 },
            notes: 1,
        };
        std::fs::create_dir(&job.folder).or_raise(failed)?;
        let mut hand = self.start(&job, None, self.memory, false)?;
        let Done { report, live, .. } = hand.build(&self.order(Tell::default(), None)).await?;
        let settled = hand.settled().await?;
        let said = hand.said().await;
        if let Some(says) = settled.trouble {
            exn::bail!(Error::Build { says });
        }
        if live { Ok(said) } else { Err(Error::Build { says: report.trim_end().to_owned() }.into()) }
    }

    /// The most pictures a build names of those that wait to be shrunk.
    pub(super) const LATER: usize = 64;
    /// What the program takes for itself.
    const OWN: u64 = 32 << 20;
    /// What the stack of a thread counts for.
    const STACK: u64 = 2 << 20;

    /// The most memory it takes to shrink pictures of this `cost` on so many threads.
    pub(super) fn shrinking(&self, cost: u64, threads: usize) -> u64 {
        Self::OWN.saturating_add(Self::STACK.saturating_mul(threads as u64)).saturating_add(cost).min(self.memory)
    }

    /// The most memory it takes to read a push for a folder with this `room`: a file, what it was before, and how they differ.
    pub(super) fn reading(&self, room: Room) -> u64 {
        Self::OWN.saturating_add(room.file_bytes.saturating_mul(3)).min(self.memory)
    }

    /// The most memory for one picture: what is left when it is shrunk alone, and at least half in a small lease.
    fn picture(&self, room: Room) -> u64 {
        let rest = Self::OWN + Self::STACK;
        self.memory.saturating_sub(rest.saturating_add(room.file_bytes)).max(self.memory / 2)
    }

    /// Whether a folder is small enough for its builder to hold on to all of it.
    pub(super) fn remembers(&self, inbox: &Inbox) -> bool {
        inbox.held().bytes <= self.remember
    }

    fn build(&self, job: &Job, made: Option<Made>, memory: u64, lasting: bool) -> Command {
        let mut command = self.command("press", job);
        command.arg("--site").arg(job.within(&job.site)).arg("--address").arg(job.address.to_string());
        command.arg("--ink").arg(job.ink.to_string());
        if let Some(Made(by)) = made {
            command.arg("--by").arg(by.to_string());
        }
        command.arg(format!("--name={}", job.name));
        if !lasting {
            command.arg("--once");
        }
        if self.cards {
            command.arg("--cards");
        }
        let sizes = [("--memory", memory), ("--max-memory", self.memory), ("--max-report", self.report)];
        Self::sizes(&mut command, &sizes);
        Self::limit(&mut command, &[("--later", Self::LATER as u64)]);
        self.apart(&mut command, self.threads);
        command
    }

    /// The program that shrinks pictures of a folder, with so much memory, on so many threads.
    pub(super) fn shrink(&self, job: &Job, memory: u64, threads: NonZeroUsize) -> Command {
        let mut command = self.command("shrink", job);
        let together = memory.saturating_sub(self.shrinking(0, threads.get()));
        Self::sizes(&mut command, &[("--max-memory", memory), ("--together", together)]);
        self.apart(&mut command, threads);
        command
    }

    /// The program at work on one folder, one line asked for at a time.
    fn command(&self, verb: &str, job: &Job) -> Command {
        let Room { files, file_bytes, total_bytes, .. } = job.room;
        let mut command = Command::new(&self.program);
        command.current_dir(&job.root).arg(verb).arg(job.within(&job.folder));
        command.arg("--cache").arg(job.within(&job.cache));
        let sizes = [
            ("--max-file-bytes", file_bytes),
            ("--max-bytes", total_bytes),
            ("--max-output", self.output),
            ("--picture-memory", self.picture(job.room)),
            ("--cache-bytes", self.cache),
        ];
        Self::sizes(&mut command, &sizes);
        Self::limit(&mut command, &[("--max-files", files as u64), ("--max-notes", job.notes as u64)]);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
        command
    }

    /// The program that reads a push and says what `tip` holds, for a folder that holds `old`.
    #[must_use]
    pub fn unpack(&self, repo: &git::Repo, tip: ObjectId, old: Option<ObjectId>, room: Room) -> Command {
        let mut command = Command::new(&self.program);
        command.arg("unpack").arg(repo.objects()).arg(repo.incoming()).arg("--tip").arg(tip.to_string());
        if let Some(old) = old {
            command.arg("--old").arg(old.to_string());
        }
        command.arg("--max-files").arg(room.files.to_string());
        Self::sizes(&mut command, &[("--max-file-bytes", room.file_bytes), ("--max-memory", self.reading(room))]);
        self.apart(&mut command, self.threads);
        command
    }

    fn limit(command: &mut Command, limits: &[(&str, u64)]) {
        for (name, most) in limits {
            command.arg(name).arg(most.to_string());
        }
    }

    /// The same for sizes, which the other end reads with their unit.
    fn sizes(command: &mut Command, limits: &[(&str, u64)]) {
        for (name, most) in limits {
            command.arg(name).arg(format!("{most}B"));
        }
    }

    /// Keeps a worker from what is not its business: the server's own environment, and with `confine` the rest.
    fn apart(&self, command: &mut Command, threads: NonZeroUsize) {
        command.arg(format!("--confine={}", self.confine));
        command.env_clear().env("RAYON_NUM_THREADS", threads.to_string());
    }
}

#[cfg(test)]
mod tests;
