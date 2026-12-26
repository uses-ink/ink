use std::io::{BufRead as _, BufReader, Lines, Read as _, Write as _};
use std::net::TcpStream;
use std::process::{Child, ChildStderr, Command, Stdio};

use rustix::process::{Pid, Signal, kill_process};

use crate::server;

/// A server started by a test, killed with it even when it fails.
pub struct Running {
    pub child: Child,
    said: Lines<BufReader<ChildStderr>>,
    up: String,
}

impl Running {
    pub const WORDS: [&str; 7] =
        ["run", "--domain", "http://localhost", "--ssh.listen", "127.0.0.1:0", "--http.listen", "127.0.0.1:0"];

    /// Starts one on `folder`, and waits until it is up.
    pub fn start(folder: &tempfile::TempDir, words: &[&str]) -> Self {
        Self::of(server(folder, &[&Self::WORDS, words].concat()))
    }

    /// The one `server` starts, once it is up.
    pub fn of(mut server: Command) -> Self {
        let mut child = server.stderr(Stdio::piped()).spawn().unwrap();
        let said = BufReader::new(child.stderr.take().unwrap()).lines();
        let mut running = Self { child, said, up: String::new() };
        running.up = running.hear("ink is up");
        running
    }

    /// The next line of its log that has `text` in it.
    pub fn hear(&mut self, text: &str) -> String {
        let mut before = Vec::new();
        for line in self.said.by_ref().map(Result::unwrap) {
            if line.contains(text) {
                return line;
            }
            before.push(line);
        }
        panic!("it ended and never said {text:?}, but this: {before:#?}")
    }

    /// Stops it, and gives all it said since what was last heard.
    pub fn rest(&mut self) -> Vec<String> {
        self.child.kill().unwrap();
        self.said.by_ref().map(Result::unwrap).collect()
    }

    /// Asks it to stop, and gives all it said since what was last heard, to the last line.
    pub fn stop(&mut self) -> Vec<String> {
        kill_process(Pid::from_child(&self.child), Signal::TERM).unwrap();
        self.said.by_ref().map(Result::unwrap).collect()
    }

    /// All it answers to who asks for the page at `path` of wren.
    pub fn read(&self, path: &str) -> String {
        let mut web = TcpStream::connect(self.at("http")).unwrap();
        write!(web, "GET {path} HTTP/1.1\r\nHost: wren.localhost\r\nConnection: close\r\n\r\n").unwrap();
        let mut answer = String::new();
        web.read_to_string(&mut answer).unwrap();
        answer
    }

    /// An address it said it listens on.
    pub fn at(&self, name: &str) -> String {
        if let Ok(up) = serde_json::from_str::<serde_json::Value>(&self.up) {
            return up[name].as_str().unwrap().to_owned();
        }
        let after = self.up.split_once(&format!(" {name}=")).unwrap().1;
        after.split_whitespace().next().unwrap().to_owned()
    }
}

/// `by` with the words it has, then the program that `server` starts with all of its own, in the same place.
pub fn like(mut by: Command, server: &Command) -> Command {
    by.arg(server.get_program()).args(server.get_args()).env_clear();
    by.current_dir(server.get_current_dir().unwrap());
    by.envs(server.get_envs().filter_map(|(name, value)| Some((name, value?))));
    by
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // A child it was just starting has all it had open, the lock on its folder too, until it is a program of its own. That
        // ends its log as well.
        self.said.by_ref().for_each(drop);
    }
}
