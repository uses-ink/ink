//! Two writers who each do several things at once, and their host beside them in another program, until either is killed.
//! What is on the disk then is what some order of all that was answered leaves, and of what was not any part.

mod model;
mod order;
mod server;
mod work;

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, Stdio};

use camino::Utf8Path;
use rand::rngs::SmallRng;
use rand::{RngExt as _, SeedableRng as _};
use rustix::process::Signal;

use super::Layout;
use super::killed::town::{Town, handle, tree};
use super::killed::{told, trace};
use model::State;
use work::{Line, Side};

/// Where the numbers come from, for a round that went wrong to be run again.
const SEED: &str = "INK_TEST_BUSY_SEED";
/// How many rounds are run, when not the usual few.
const ROUNDS: &str = "INK_TEST_BUSY_ROUNDS";
const LOG: &str = "INK_TEST_BUSY_LOG";

/// What the two programs that are killed do; by itself it has nothing to do.
#[test]
fn the_one_that_is_killed() {
    let (Some(root), Some(side), Some(log), Some(seed)) = (told(trace::ROOT), told(trace::WORK), told(LOG), told(SEED))
    else {
        return;
    };
    let side = side.parse::<Side>().unwrap();
    side.run(Layout::new(root), log.as_ref(), seed.parse().unwrap());
}

/// Runs both sides on a folder until they are through or killed, and gives what they said they did.
fn round(root: &Utf8Path, log: &Utf8Path, seed: u64) -> Vec<Line> {
    std::fs::write(log, "").unwrap();
    let sides = [Side::Server, Side::Host].map(|side| {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", "layout::busy::the_one_that_is_killed", "--test-threads=1"]);
        child.env(trace::ROOT, root).env(trace::WORK, side.as_ref()).env(LOG, log).env(SEED, seed.to_string());
        child.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    });
    for side in sides {
        let ended = side.wait_with_output().unwrap();
        let killed = ended.status.signal() == Some(Signal::KILL.as_raw());
        assert!(killed || ended.status.success(), "seed {seed}: {ended:?}");
    }
    let text = std::fs::read_to_string(log).unwrap();
    let lines = text.lines().filter(|line| !line.is_empty()).map(serde_json::from_str);
    lines.filter(|line| !line.as_ref().is_err_and(serde_json::Error::is_eof)).collect::<Result<_, _>>().unwrap()
}

/// What each file in a folder says; the first line of it, for it is one.
fn says(folder: &Utf8Path) -> BTreeMap<String, String> {
    let files = if folder.exists() { tree(folder) } else { BTreeMap::new() };
    files.into_iter().map(|(name, text)| (name, String::from_utf8(text).unwrap())).collect()
}

/// What there is of a writer once a server has started again and they have come back.
fn found(town: &Town, who: &str) -> State {
    let who = handle(who);
    let (layout, gone) = (&town.0, town.writers().gone(&who).unwrap());
    let due = layout.due(&who).exists() || layout.ahead(&who).exists();
    if layout.sent(&who) {
        drop(town.inbox(&who));
    }
    let places = layout.places(&who);
    let older = places.before.join("older");
    let numbers = older.read_dir_utf8().map_or_else(|_| Vec::new(), |all| all.map(Result::unwrap).collect());
    // One that was on its way out has no number.
    let mut numbers: Vec<u64> = numbers.iter().filter_map(|entry| entry.file_name().parse().ok()).collect();
    numbers.sort_unstable();
    let older = numbers.into_iter().rev().map(|number| older.join(number.to_string()));
    let before = [places.before.join("kept")].into_iter().filter(|kept| kept.exists()).chain(older);
    let before = before.map(|folder| says(&folder)).collect();
    if gone.is_some_and(|gone| gone == crate::writers::Gone::Left) {
        assert_eq!(tree(&layout.writer(&who)).into_keys().collect::<Vec<_>>(), ["who"], "{who} has left");
        assert!(!layout.made(&who).exists() && !due, "{who} has left");
    }
    assert!(!places.aside.exists() && layout.others(&who).unwrap().is_empty(), "{who}");
    State { gone, files: says(&places.files), before, raised: false, due }
}

#[test]
fn whatever_two_writers_and_the_host_do_at_once_some_order_of_it_is_on_the_disk() {
    let seed = told(SEED).map_or_else(rand::random, |seed| seed.parse().unwrap());
    let rounds = told(ROUNDS).map_or(6, |rounds| rounds.parse().unwrap());
    let mut random = SmallRng::seed_from_u64(seed);
    let temp = tempfile::tempdir().unwrap();
    let temp = Utf8Path::from_path(temp.path()).unwrap();
    let town = Town::new(&temp.join("ink"));
    let mut before = ["wren", "robin"].map(|who| found(&town, who));
    for nth in 0..rounds {
        let lines = round(town.0.root(), &temp.join("log"), random.random());
        town.again();
        for (who, state) in ["wren", "robin"].into_iter().zip(&mut before) {
            let now = found(&town, who);
            if !order::explains(state, &lines, who, &now) {
                let said: Vec<_> =
                    lines.iter().filter(|line| line.who() == Some(who)).map(ToString::to_string).collect();
                panic!(
                    "seed {seed}, round {nth}, {who}: no order of\n{}\nleads from\n{state:#?}\nto\n{now:#?}",
                    said.join("\n")
                );
            }
            *state = now;
        }
    }
}
