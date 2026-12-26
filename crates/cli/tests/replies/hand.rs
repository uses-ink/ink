//! The program that builds for a server, as that sees it.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use model::{Answer, Letters, Order, Tells};

use crate::Place;

pub const WORDS: [&str; 9] =
    ["press", "notes", "--site", "site", "--address", "https://wren.uses.ink", "--cache", "cache", "--max-report"];

/// One at work, killed with the test.
pub struct Hand {
    pub child: Child,
    pub to: Option<ChildStdin>,
    pub from: BufReader<ChildStdout>,
}

/// How many filters of its calls a thread has.
#[cfg(target_os = "linux")]
pub fn filters(task: &std::path::Path) -> Option<u32> {
    let status = std::fs::read_to_string(task.join("status")).ok()?;
    status.lines().find_map(|line| line.strip_prefix("Seccomp_filters:"))?.trim().parse().ok()
}

impl Hand {
    pub fn of(mut ink: Command) -> Self {
        let ink = ink.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = ink.spawn().unwrap();
        let (to, from) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        Self { child, to, from }
    }

    pub fn new(place: &Place, more: &[&str]) -> Self {
        Self::of(place.ink(&[&WORDS[..], &["100000B", "--max-memory", "1000000000B"], more].concat()))
    }

    pub fn hear(&mut self) -> Option<Answer> {
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        (!line.is_empty()).then(|| serde_json::from_str(&line).unwrap())
    }

    /// What it says to a build, all of it or only what is new.
    pub fn build(&mut self, whole: bool) -> Option<[Answer; 2]> {
        self.ask(&Self::order(whole))
    }

    pub fn order(whole: bool) -> Order {
        Order {
            front: None,
            now: "2026-12-23T00:00Z".parse().unwrap(),
            tells: if whole { Tells::All } else { Tells::News },
            again: false,
            sent: std::collections::BTreeMap::new(),
            after: None,
            secret: None,
            colour: false,
            letters: Letters::All,
        }
    }

    pub fn ask(&mut self, order: &Order) -> Option<[Answer; 2]> {
        let _ = writeln!(self.to.as_mut().unwrap(), "{}", serde_json::to_string(order).unwrap());
        Some([self.hear()?, self.hear()?])
    }

    /// The report of a build that went live and is safe.
    pub fn live(&mut self, whole: bool) -> String {
        let [live, settled] = self.build(whole).unwrap();
        assert_eq!(settled, Answer::Settled { safe: true, short: false, trouble: None });
        let Answer::Live { report, .. } = live else { panic!("{live:?}") };
        report
    }

    /// How many threads there are once each has so many filters of its calls. The runner of the tests ends one that waits
    /// in vain.
    #[cfg(target_os = "linux")]
    pub fn filtered(&self, wanted: u32) -> usize {
        let tasks = format!("/proc/{}/task", self.child.id());
        loop {
            // One that ended meanwhile has none.
            let each = std::fs::read_dir(&tasks).unwrap().filter_map(|task| filters(&task.unwrap().path()));
            let each: Vec<_> = each.collect();
            if each.iter().all(|count| *count == wanted) {
                return each.len();
            }
            std::thread::yield_now();
        }
    }

    /// Its exit code and what it says on stderr, once it ends.
    pub fn ended(mut self) -> (Option<i32>, String) {
        let mut said = String::new();
        self.child.stderr.take().unwrap().read_to_string(&mut said).unwrap();
        (self.child.wait().unwrap().code(), said)
    }
}
