use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Arc;

use camino::{Utf8Path, Utf8PathBuf};
use disk::{Boot, Inbox, Pack, Published, Room, Squeeze};
use jiff::Timestamp;
use model::{Artifacts, Handle, Hash, Route};
use russh::keys::PrivateKey;
use russh::keys::ssh_key::private::Ed25519Keypair;

use super::Layout;
use crate::front::{Book, Fronts, Served, State, Tie, Whose};
use crate::kept::Kept;
use crate::keys::Account;
use crate::reads::{Hit, Reads, Source};
use crate::writers::Writers;

/// What each writer had in their one post, the first first.
pub const ALL: [&str; 3] = ["one", "two", "three"];

pub fn handle(name: &str) -> Handle {
    name.parse().unwrap()
}

/// Who comes with the key of this writer, the same each time.
pub fn account(who: &Handle) -> Account {
    let seed = who.as_str().bytes().fold(0, u8::wrapping_add);
    let key = PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32])).public_key().clone();
    Account { handle: who.clone(), key }
}

/// Every file in a folder, with what it holds.
pub fn tree(root: &Utf8Path) -> BTreeMap<String, Vec<u8>> {
    let (mut all, mut left) = (BTreeMap::new(), vec![root.to_owned()]);
    while let Some(folder) = left.pop() {
        for entry in folder.read_dir_utf8().unwrap() {
            let path = entry.unwrap().into_path();
            if path.is_dir() {
                left.push(path);
            } else {
                all.insert(path.strip_prefix(root).unwrap().to_string(), std::fs::read(&path).unwrap());
            }
        }
    }
    all
}

/// Whether a file is one that a stop kept from being whole.
fn half(path: &str) -> bool {
    Utf8Path::new(path).file_name().is_some_and(disk::whole::half)
}

/// A server's folder with two writers, wren and robin, who each have something of every kind.
pub struct Town(pub Layout);

impl Town {
    pub fn new(root: &Utf8Path) -> Self {
        let town = Self(Layout::new(root));
        town.0.claim().unwrap().bring().unwrap();
        for name in ["wren", "robin"] {
            town.join(&handle(name));
        }
        town
    }

    fn join(&self, who: &Handle) {
        let (layout, random) = (&self.0, &mut rand::rng());
        let invite = self.writers().invite(None, random).unwrap();
        self.writers().join(&account(who), &invite, 1, random).unwrap();
        for text in ALL {
            self.publish(who, text);
        }
        let at = Timestamp::UNIX_EPOCH;
        let name: model::Front = format!("blog.{who}.test").parse().unwrap();
        let tie = Tie { state: State::Live, ..Tie::new(name.clone(), at) };
        let book = Book { tie: Some(tie), next: None, served: vec![Served { name, at }] };
        Kept::at(layout.book(who)).replace(&book).unwrap();
        Kept::at(self.name(who)).replace(&Whose(who.clone())).unwrap();
        Kept::at(layout.ahead(who)).replace(&at).unwrap();
        self.read(who);
        for path in [layout.repo(who).join("HEAD"), layout.cache(who).join("a"), layout.places(who).drafts.join("9")] {
            Layout::make(path.parent().unwrap()).unwrap();
            std::fs::write(path, "something").unwrap();
        }
    }

    /// The same once more, with what is one file under two names in the first so in the second.
    pub fn copied(&self, to: &Utf8Path) -> Self {
        assert!(Command::new("cp").args(["-a", self.0.root().as_str(), to.as_str()]).status().unwrap().success());
        Self(Layout::new(to))
    }

    pub fn writers(&self) -> Writers {
        Writers::new(self.0.clone())
    }

    /// The file that says whose the domain of this writer is.
    pub fn name(&self, who: &Handle) -> Utf8PathBuf {
        self.0.names().join(format!("blog.{who}.test"))
    }

    pub fn inbox(&self, who: &Handle) -> Arc<Inbox> {
        let some = std::num::NonZeroUsize::new(9).unwrap();
        let room = Room { files: 9, file_bytes: 99, total_bytes: 999, changes: some, spare: 0 };
        Arc::new(Inbox::open(self.0.places(who), room).unwrap())
    }

    /// Sends the one post there is, and builds a site that says the same.
    pub fn publish(&self, who: &Handle, text: &str) {
        let inbox = self.inbox(who);
        let mut draft = inbox.draft(&"hi.md".parse().unwrap()).unwrap();
        draft.write(0, text.as_bytes()).unwrap();
        draft.keep().unwrap();
        let _ = inbox.begin();
        let mut site = Artifacts::within(1 << 20);
        site.page(Route::home(), text.to_owned()).unwrap();
        Layout::make(&self.0.site(who)).unwrap();
        let pack = Pack::open(self.0.site(who), Squeeze { brotli: 1, gzip: 1 }, Boot::now()).unwrap();
        let mut pack = pack.by(Some(Hash::of(b"a test")));
        pack.take(site).unwrap();
        pack.settle(None).unwrap();
        inbox.built().unwrap();
    }

    /// Someone reads the front page, and that is written down.
    pub fn read(&self, who: &Handle) {
        let reads = Reads::new(self.0.clone(), || Timestamp::UNIX_EPOCH);
        reads.note(who, Hit::Read(Route::home(), Source::Unsaid));
        reads.settle(|_, _| false);
    }

    /// What the site says; it is there and whole.
    pub fn served(&self, who: &Handle) -> String {
        let site = Published::open(&self.0.site(who), Boot::now().as_ref()).unwrap().expect("there is no site");
        String::from_utf8(site.read(&Route::home()).unwrap()).unwrap()
    }

    /// What the post says now, and then what it said before each of the last changes; nothing where there was none.
    pub fn states(&self, who: &Handle) -> Vec<String> {
        let before = self.0.places(who).before;
        let mut older: Vec<_> = before
            .join("older")
            .read_dir_utf8()
            .map_or_else(|_| Vec::new(), |all| all.map(|one| one.unwrap().into_path()).collect());
        older.sort_by_key(|path| std::cmp::Reverse(path.file_name().unwrap().parse::<u64>().unwrap()));
        let all = [self.0.folder(who), before.join("kept")].into_iter().chain(older);
        all.filter(|path| path.exists())
            .map(|path| std::fs::read_to_string(path.join("hi.md")).unwrap_or_default())
            .collect()
    }

    /// All there is of one writer, but what was never whole.
    pub fn of(&self, who: &Handle) -> [BTreeMap<String, Vec<u8>>; 3] {
        [self.0.writer(who), self.0.made(who), self.0.built(who)].map(|path| {
            let mut all = if path.exists() { tree(&path) } else { BTreeMap::new() };
            all.retain(|path, _| !half(path));
            all
        })
    }

    /// What a start does before anyone is let in.
    pub fn again(&self) {
        self.0.claim().unwrap().bring().unwrap();
        let all = self.0.everyone().unwrap().whole().unwrap();
        self.0.sweep(&all).whole().unwrap();
        Fronts::new(self.0.clone()).free().unwrap().whole().unwrap();
        for who in all {
            self.writers().finish(&who).unwrap();
        }
        let left: Vec<_> = [self.0.writers(), self.0.names()].iter().flat_map(|path| tree(path).into_keys()).collect();
        assert!(!left.iter().any(|path| half(path)), "{left:?}");
    }
}
