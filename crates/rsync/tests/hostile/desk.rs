//! The folder a client written by hand sends to.

use std::sync::Arc;

use camino::Utf8PathBuf;
use disk::{Inbox, Places, Room, Tally};
use ink_rsync::{Error, Intake, Limits, Note, Outcome};
use tokio::runtime::{Builder, Runtime};

use super::said::{SEED, Turns};

const WORDS: [&str; 5] = ["--server", "--delete", "--partial", ".", "/"];

/// A folder to send to, with one file in it.
pub struct Desk {
    /// The short flags of the client.
    pub flags: &'static str,
    temp: tempfile::TempDir,
    pub inbox: Arc<Inbox>,
    runtime: Runtime,
}

impl Desk {
    pub fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let at = |name: &str| Utf8PathBuf::from_path_buf(temp.path().join(name)).unwrap();
        let room =
            Room { files: 5, file_bytes: 1000, total_bytes: 2000, changes: std::num::NonZeroUsize::MIN, spare: 0 };
        let inbox = Arc::new(Inbox::open(Places::under(&at("")), room).unwrap());
        std::fs::write(at("files/old.md"), "old").unwrap();
        let runtime = Builder::new_multi_thread().worker_threads(1).build().unwrap();
        Self { flags: "-re.", temp, inbox, runtime }
    }

    pub fn send(&self, said: &[u8]) -> (Tally<Note>, Result<(), Error>) {
        let words = WORDS.into_iter().chain([self.flags]).map(str::to_owned).collect();
        let intake = Intake::new(
            Arc::clone(&self.inbox),
            words,
            SEED * 2,
            Limits { said: 1000, notes: 9 },
            Turns(said, false),
            tokio::io::sink(),
        );
        let Outcome { tally, ended, .. } = self.runtime.block_on(intake.run());
        (tally, ended.map_err(|error| (*error).clone()))
    }

    /// The names in the writer's folder, after checking that nothing is beside it.
    pub fn names(&self) -> Vec<String> {
        let list = |name: &str| {
            let entries = std::fs::read_dir(self.temp.path().join(name)).unwrap();
            let mut names: Vec<_> = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            names
        };
        let beside: Vec<_> = list("").into_iter().filter(|name| name != "due" && name != "before").collect();
        assert_eq!((beside, list("drafts").len()), (vec!["drafts".to_owned(), "files".to_owned()], 0));
        list("files")
    }
}
