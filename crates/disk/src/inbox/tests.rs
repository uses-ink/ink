mod deep;
mod due;
mod look;
mod may;
mod open;
mod over;
mod seen;
mod shut;
mod tidy;
mod undo;
mod walk;

use std::io::Read as _;
use std::sync::Arc;

use camino::Utf8PathBuf;
use model::{Path, Place, Size};

use super::{Held, Inbox, Places, Room};
use crate::Error;

const ROOM: Room =
    Room { files: 6, file_bytes: 10, total_bytes: 20, changes: std::num::NonZeroUsize::new(3).unwrap(), spare: 0 };

struct Desk {
    _temp: tempfile::TempDir,
    root: Utf8PathBuf,
    inbox: Arc<Inbox>,
}

impl Desk {
    fn new() -> Self {
        Self::with(ROOM)
    }

    fn with(limits: Room) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let inbox = Arc::new(Inbox::open(Places::under(&root), limits).unwrap());
        Self { _temp: temp, root, inbox }
    }

    fn send(&self, name: &str, text: &str) -> exn::Result<(), Error> {
        let mut draft = self.inbox.draft(&path(name))?;
        draft.write(0, text.as_bytes())?;
        draft.keep()
    }

    fn read(&self, name: &str) -> String {
        let mut text = String::new();
        self.inbox.read(&path(name)).unwrap().read_to_string(&mut text).unwrap();
        text
    }

    /// What it holds, after checking that a count from nothing agrees.
    fn held(&self) -> (usize, u64) {
        let Held { files, bytes } = self.inbox.held();
        assert_eq!(self.inbox.count().unwrap(), self.inbox.held(), "the count drifted from the folder");
        (files, bytes)
    }
}

fn path(text: &str) -> Path {
    text.parse().unwrap()
}

fn why<T>(result: exn::Result<T, Error>) -> Error {
    (*result.err().unwrap()).clone()
}

#[test]
fn a_file_shows_up_whole_once_it_is_kept() {
    let desk = Desk::new();
    let mut draft = desk.inbox.draft(&path("notes/a.md")).unwrap();
    draft.write(2, b"lo").unwrap();
    draft.write(0, b"he").unwrap();
    assert_eq!(desk.inbox.list(&Place::Root).unwrap(), []);
    draft.keep().unwrap();
    assert_eq!(desk.read("notes/a.md"), "helo");
    assert_eq!(desk.held(), (2, 4));
    desk.send("notes/a.md", "again").unwrap();
    assert_eq!((desk.read("notes/a.md").as_str(), desk.held()), ("again", (2, 5)));
}

#[test]
fn a_file_dropped_halfway_never_was() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.write(0, b"tw").unwrap();
    assert_eq!(desk.inbox.held(), Held { files: 2, bytes: 5 });
    drop(draft);
    assert_eq!((desk.read("a.md").as_str(), desk.held()), ("one", (1, 3)));
    assert_eq!(std::fs::read_dir(desk.root.join("drafts")).unwrap().count(), 0);
}

#[test]
fn a_part_of_a_file_can_be_changed() {
    let desk = Desk::new();
    desk.send("a.md", "one two").unwrap();
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.load().unwrap();
    draft.write(4, b"six").unwrap();
    draft.keep().unwrap();
    assert_eq!((desk.read("a.md").as_str(), desk.held()), ("one six", (1, 7)));
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.load().unwrap();
    draft.resize(3).unwrap();
    draft.keep().unwrap();
    assert_eq!((desk.read("a.md").as_str(), desk.held()), ("one", (1, 3)));
}

#[test]
fn a_folder_never_holds_more_than_its_room() {
    let desk = Desk::new();
    assert_eq!(why(desk.send("a.md", "0123456789a")), Error::Big { path: "a.md".into(), limit: Size(10) });
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    assert!(matches!(why(draft.write(u64::MAX, b"x")), Error::Big { .. }));
    assert!(matches!(why(draft.resize(11)), Error::Big { .. }));
    drop(draft);
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    assert_eq!(why(desk.send("c.md", "0")), Error::Full { limit: Size(20) });
    assert_eq!(desk.held(), (2, 20));
    desk.inbox.remove(&path("a.md")).unwrap();
    for name in ["c", "d", "e", "f", "g"] {
        desk.inbox.folder(&path(name)).unwrap();
    }
    assert_eq!(why(desk.send("h.md", "")), Error::Many { limit: 6 });
    assert_eq!(why(desk.inbox.folder(&path("h"))), Error::Many { limit: 6 });
    desk.inbox.clear(&path("g")).unwrap();
    assert_eq!(why(desk.send("x/h.md", "")), Error::Many { limit: 6 });
    assert_eq!(desk.held(), (5, 10));
}

#[test]
fn what_is_refused_for_want_of_room_leaves_no_folder_behind() {
    let desk = Desk::new();
    let many = Error::Many { limit: 6 };
    assert_eq!(why(desk.send("a/b/c/d/e/f/g.md", "x")), many);
    assert_eq!(why(desk.inbox.folders(&path("a/b/c/d/e/f/g"))), many);
    assert_eq!(desk.held(), (0, 0));
    desk.inbox.folders(&path("a/b/c/d/e/f")).unwrap();
    assert_eq!(desk.held(), (6, 0));
}

#[test]
fn moving_and_deleting_keep_the_count() {
    let desk = Desk::new();
    desk.send("a.md", "a").unwrap();
    desk.send("b.md", "bb").unwrap();
    desk.inbox.folder(&path("notes")).unwrap();
    let moved = |from: &str, to: &str, over| desk.inbox.rename(&path(from), &path(to), over);
    assert_eq!(why(moved("a.md", "b.md", false)), Error::Exists { path: "b.md".into() });
    assert_eq!(why(moved("a.md", "notes", true)), Error::Exists { path: "notes".into() });
    assert_eq!(why(moved("c.md", "d.md", true)), Error::Missing { path: "c.md".into() });
    moved("a.md", "a.md", true).unwrap();
    moved("a.md", "b.md", true).unwrap();
    moved("b.md", "notes/c.md", false).unwrap();
    assert_eq!((desk.read("notes/c.md").as_str(), desk.held()), ("a", (2, 1)));
    assert!(matches!(why(desk.inbox.clear(&path("notes"))), Error::Occupied { .. }));
    assert!(matches!(why(desk.inbox.remove(&path("notes"))), Error::Folder { .. }));
    moved("notes", "essays", false).unwrap();
    desk.inbox.remove(&path("essays/c.md")).unwrap();
    desk.inbox.clear(&path("essays")).unwrap();
    assert_eq!(desk.held(), (0, 0));
}

#[test]
fn a_link_leads_nowhere_outside() {
    let desk = Desk::new();
    std::fs::write(desk.root.join("secret"), "x").unwrap();
    std::os::unix::fs::symlink("..", desk.root.join("files/up")).unwrap();
    assert!(desk.inbox.read(&path("up/secret")).is_err());
    assert!(desk.inbox.list(&Place::At(path("up"))).is_err());
    assert!(desk.send("up/new", "x").is_err());
    assert!(!desk.root.join("new").exists());
}

#[test]
fn a_folder_and_a_file_are_not_one_another() {
    let desk = Desk::new();
    desk.send("a", "a").unwrap();
    desk.inbox.folder(&path("b")).unwrap();
    assert_eq!(why(desk.inbox.read(&path("b"))), Error::Folder { path: "b".into() });
    assert_eq!(why(desk.send("b", "x")), Error::Folder { path: "b".into() });
    assert!(desk.send("a/c.md", "x").is_err());
    assert_eq!(why(desk.inbox.folder(&path("a"))), Error::Exists { path: "a".into() });
    assert_eq!(desk.held(), (2, 1));
}

#[test]
fn a_draft_loaded_is_the_file_and_nothing_of_before() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.write(0, b"longer").unwrap();
    draft.load().unwrap();
    draft.keep().unwrap();
    assert_eq!((desk.read("a.md").as_str(), desk.held()), ("one", (1, 3)));
}
