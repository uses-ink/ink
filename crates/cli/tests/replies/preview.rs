//! `ink serve` as it runs: where it is, what it says to do, and that it says a thing once.

use std::io::{BufRead as _, BufReader, Read, Write as _};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use crate::Place;
// Pictures are shrunk for later by what a server has, which is for linux.
#[cfg(target_os = "linux")]
use crate::shrink;

/// How long a line may take to come.
const PATIENCE: Duration = Duration::from_secs(20);

/// A preview that is running, ended with this.
pub(crate) struct Preview {
    child: Child,
    out: Receiver<String>,
    pub(crate) err: Receiver<String>,
}

impl Preview {
    pub(crate) fn start(mut ink: Command) -> Self {
        let mut child = ink.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let out = Self::lines(child.stdout.take().unwrap());
        let err = Self::lines(child.stderr.take().unwrap());
        Self { child, out, err }
    }

    fn lines(pipe: impl Read + Send + 'static) -> Receiver<String> {
        let (send, lines) = channel();
        std::thread::spawn(move || {
            BufReader::new(pipe).lines().map_while(Result::ok).try_for_each(|line| send.send(line))
        });
        lines
    }

    /// The lines up to the one that has `part`.
    pub(crate) fn until(lines: &Receiver<String>, part: &str) -> String {
        let mut said = String::new();
        while !said.contains(part) {
            let line = lines.recv_timeout(PATIENCE).unwrap_or_else(|_| panic!("no {part:?} in:\n{said}"));
            said = said + &line + "\n";
        }
        said
    }

    /// The port it says it is on.
    fn port(&self) -> u16 {
        let greeting = Self::until(&self.out, "http://localhost:");
        let (_, after) = greeting.split_once("http://localhost:").unwrap();
        after.split_once('/').unwrap().0.parse().unwrap()
    }

    /// The answer to a request, with its head.
    fn get(port: u16, path: &str) -> String {
        let mut web = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        web.set_read_timeout(Some(PATIENCE)).unwrap();
        write!(web, "GET {path} HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\r\n").unwrap();
        let mut answer = Vec::new();
        web.read_to_end(&mut answer).unwrap();
        String::from_utf8_lossy(&answer).into_owned()
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        // It may have ended by itself, which the test that looks at its words then tells.
        drop(self.child.kill());
        drop(self.child.wait());
    }
}

#[test]
fn a_port_that_is_taken_is_not_the_end() {
    let place = Place::new();
    // Held here, or else by another program.
    let _usual = std::net::TcpListener::bind("127.0.0.1:4747");
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache"]));
    let greeting = Preview::until(&preview.out, "4747 is in use");
    let (_, after) = greeting.split_once("http://localhost:").unwrap();
    let fallen: u16 = after.split_once('/').unwrap().0.parse().unwrap();
    assert_ne!(fallen, 4747);
    let answered = Preview::get(fallen, "/");
    assert!(answered.starts_with("HTTP/1.1 200"), "{answered}");

    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port().to_string();
    let done = place.ink(&["serve", "notes", "--cache", "cache", "--port", &port]).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.code() == Some(3) && said.contains("leave --port out"), "{said}");
}

#[test]
fn a_preview_ends_its_greeting_in_how_to_publish() {
    let place = Place::new();
    std::fs::write(place.path().join("notes/_ink.toml"), "server = \"uses.ink\"\n").unwrap();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0"]));
    Preview::until(&preview.out, "serving notes on");
    let said = Preview::until(&preview.err, "publish it");
    assert!(said.contains("_ink.toml sends this folder to uses.ink\n    rsync -r notes/ uses.ink:/"), "{said}");
}

#[test]
fn a_preview_shows_what_ink_puts_under_a_page_it_hosts() {
    let place = Place::new();
    std::fs::write(place.path().join("notes/boat.md"), "# Boat\n").unwrap();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0"]));
    let page = Preview::get(preview.port(), "/boat/");
    assert!(page.contains("made with"), "{page}");
}

// Its picture is made where those of a server are.
#[cfg(target_os = "linux")]
#[test]
fn a_picture_is_shown_as_it_is_until_its_smaller_copies_are_made() {
    let (place, _) = shrink::place();
    std::fs::write(place.path().join("notes/boat.md"), "![a canal](canal.png)\n").unwrap();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0"]));
    let port = preview.port();
    // Answered once there is a build after the first, and nobody saved anything.
    assert!(Preview::get(port, "/.ink/next?0").starts_with("HTTP/1.1 200"));
    let page = Preview::get(port, "/boat/");
    assert!(page.contains("canal.png-640w.avif"), "{page}");
}

#[test]
fn no_page_of_another_site_may_use_an_answer() {
    let (place, _) = shrink::place();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0"]));
    let port = preview.port();
    for path in ["/canal.png", "/", "/nothing", "/.ink/live.js"] {
        let answer = Preview::get(port, path).to_ascii_lowercase();
        assert!(answer.contains("cross-origin-resource-policy: same-origin\r\n"), "{path}: {answer}");
    }
}

#[test]
fn a_program_is_told_the_address_in_a_line_of_its_own() {
    let place = Place::new();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0", "--json"]));
    let said = Preview::until(&preview.out, "serving");
    assert!(said.lines().all(|line| line.starts_with('{')), "{said}");
}

#[test]
fn an_address_written_apart_from_lan_is_told_how_it_is_written() {
    let place = Place::new();
    for words in [&["serve", "--lan", "192.168.1.5"][..], &["serve", "notes", "--lan", "192.168.1.5"]] {
        let done = place.ink(words).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.code() == Some(2) && said.contains("--lan=192.168.1.5"), "{words:?}: {said}");
    }
}

#[test]
fn an_address_strangers_may_reach_is_refused_and_says_why() {
    let place = Place::new();
    for address in ["8.8.8.8", "100.64.3.4", "0.0.0.0"] {
        let words = ["serve", "notes", "--cache", "cache", &format!("--lan={address}")];
        let done = place.ink(&words).output().unwrap();
        let said = String::from_utf8_lossy(&done.stderr);
        let told = said.contains("cli.public") && said.contains("unencrypted");
        assert!(done.status.code() == Some(2) && told, "{address}: {said}");
    }
}

#[test]
fn a_folder_that_is_moved_away_is_said_once() {
    let place = Place::new();
    let preview = Preview::start(place.ink(&["serve", "notes", "--cache", "cache", "--port", "0"]));
    Preview::until(&preview.out, "serving notes on");
    std::fs::rename(place.path().join("notes"), place.path().join("gone")).unwrap();
    let mut said = Preview::until(&preview.err, "help:");
    // What moving it sets off has all been heard of well within this.
    while let Ok(line) = preview.err.recv_timeout(Duration::from_millis(600)) {
        said = said + &line + "\n";
    }
    assert_eq!(said.matches("is not there").count(), 1, "{said}");
}
