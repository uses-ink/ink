//! A terminal with `ssh` in it, and what is seen there.

use std::io::{Read as _, Write as _};
use std::num::NonZeroU16;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use tokio::time::Instant;

use crate::town::Town;

/// Someone at a terminal of 80 by 24, with `ssh` in it.
pub struct Seat {
    ssh: Child,
    keys: ChildStdin,
    sent: Receiver<Vec<u8>>,
    screen: vt100::Parser,
}

impl Seat {
    pub fn new(town: &Town, who: &str, term: &str) -> Self {
        Self::at(town, who, term, "127.0.0.1")
    }

    pub fn at(town: &Town, who: &str, term: &str, to: &str) -> Self {
        let mut ssh = town.client("ssh", who);
        ssh.args(["-tt", to]).env("TERM", term);
        let mut ssh = ssh.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let (keys, mut out) = (ssh.stdin.take().unwrap(), ssh.stdout.take().unwrap());
        let (part, sent) = channel();
        std::thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(many @ 1..) = out.read(&mut bytes) {
                if part.send(bytes[..many].to_vec()).is_err() {
                    break;
                }
            }
        });
        let [rows, columns] = [24, 80].map(|count| NonZeroU16::new(count).unwrap());
        Self { ssh, keys, sent, screen: vt100::Parser::new(rows, columns, 0) }
    }

    /// Waits until the screen shows this, and gives all of it.
    pub fn see(&mut self, text: &str) -> String {
        self.until(text, |seen| seen.contains(text))
    }

    /// Waits until this is what stands last on the screen: a question that is asked now.
    pub fn asked(&mut self, question: &str) -> &mut Self {
        self.until(question, |seen| seen.trim_end().ends_with(question));
        self
    }

    fn until(&mut self, text: &str, shown: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let seen = self.screen.screen().contents();
            if shown(&seen) {
                // What a frame before left blank there is not looked at.
                return seen.lines().map(str::trim_end).collect::<Vec<_>>().join("\n");
            }
            let left = Duration::from_secs(3).saturating_sub(start.elapsed());
            let Ok(part) = self.sent.recv_timeout(left) else { panic!("no {text:?} on\n{seen}") };
            self.screen.process(&part);
        }
    }

    pub fn press(&mut self, keys: &str) -> &mut Self {
        self.keys.write_all(keys.as_bytes()).unwrap();
        self
    }

    /// Whether the screen is as `ssh` found it, once it is through.
    pub fn done(mut self) -> bool {
        let code = self.ssh.wait().unwrap();
        self.sent.iter().for_each(|part| self.screen.process(&part));
        code.success() && !self.screen.screen().alternate_screen() && !self.screen.screen().hide_cursor()
    }
}
