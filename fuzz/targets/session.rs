#![no_main]
//! Any commands of `ssh uses.ink`, one channel after another on one connection, with anything sent to them: each
//! channel ends, the folder keeps to its room, and what is said without being asked for a file is safe to show.

#![expect(clippy::unwrap_used, clippy::indexing_slicing, reason = "a target: a panic is what it finds")]

#[path = "session/asked.rs"]
mod asked;
#[expect(clippy::unwrap_used, reason = "a target may panic")]
mod press;
#[path = "session/town.rs"]
mod town;
#[expect(dead_code, clippy::unwrap_used, reason = "a target uses what it needs of it, and may panic")]
mod within;

use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use within::{Within, plain};

/// What people ask for, and some of what they should not.
const COMMANDS: [&str; 24] = [
    "",
    "status",
    "stats",
    "history",
    "undo",
    "help",
    "invites",
    "keys",
    "keys add",
    "keys remove 1",
    "domain",
    "domain add a.example",
    "domain remove",
    "leave",
    "ls",
    "ls -l d",
    "cat old.md",
    "rm old.md",
    "rm -r d",
    "mv old.md d/y.md",
    "new.md",
    "d/new.md",
    "../../out.md",
    "git-receive-pack '/'",
];

/// The commands that are not answered in words.
const AS_IT_IS: [&str; 5] = ["cat", "show", "git-receive-pack", "rsync", "scp"];

#[derive(Debug, Arbitrary)]
struct Ask<'a> {
    command: Command<'a>,
    sent: &'a [u8],
    terminal: bool,
}

#[derive(Debug, Arbitrary)]
enum Command<'a> {
    Known(u8),
    /// A known one with something after it.
    More(u8, &'a str),
    Any(&'a [u8]),
}

impl Command<'_> {
    fn bytes(&self) -> Vec<u8> {
        let known = |at: u8| COMMANDS[usize::from(at) % COMMANDS.len()];
        match *self {
            Self::Known(at) => known(at).into(),
            Self::More(at, more) => format!("{} {more}", known(at)).into(),
            Self::Any(bytes) => bytes.into(),
        }
    }
}

fuzz_target!(|asks: Vec<Ask<'_>>| {
    let within = Within::new();
    std::fs::create_dir_all(within.path("ink/writers/wren/folder/d")).unwrap();
    std::fs::write(within.path("ink/writers/wren/folder/old.md"), "old").unwrap();
    let asks: Vec<(Vec<u8>, &[u8], bool)> =
        asks.iter().take(4).map(|ask| (ask.command.bytes(), ask.sent, ask.terminal)).collect();
    for ((command, ..), said) in asks.iter().zip(asked::visit(&within, &asks)) {
        // A file that is asked for comes as it is, and a program that uploads is answered in its own protocol.
        let first = command.split(u8::is_ascii_whitespace).find(|word| !word.is_empty());
        if !first.is_some_and(|word| AS_IT_IS.iter().any(|known| word == known.as_bytes())) {
            plain(&String::from_utf8_lossy(&said).replace(['\n', '\r'], " "));
        }
    }
    within.check("ink/writers/wren/folder", &["ink"]);
});
