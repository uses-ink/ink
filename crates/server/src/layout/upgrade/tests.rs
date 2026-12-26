use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt as _;
use std::process::Command;

use camino::{Utf8Path, Utf8PathBuf};
use exn::ResultExt;
use rustix::process::{Signal, getpid, kill_process};

use super::{Error, Layout, Outlook, Upgrade, Upgrades};

/// Where a process that is to be killed is told the folder, and at which point of the way it dies.
const ROOT: &str = "INK_TEST_UPGRADE_ROOT";
const AT: &str = "INK_TEST_UPGRADE_AT";

mod fresh;
mod still;

/// Two upgrades as they are to be written: each goes file by file, and takes up what another left.
const TWO: Upgrades = Upgrades(&[
    Upgrade { what: "a list becomes a file each", run: split },
    Upgrade { what: "those files move to `names`", run: moved },
]);
const NONE: Upgrades = Upgrades(&[]);

/// What a test told this process of itself, when it is the one to be killed.
#[expect(clippy::disallowed_methods, reason = "this is how one process tells the next, in a test")]
fn told(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn die(at: &str) {
    if told(AT).is_some_and(|told| told == at) {
        kill_process(getpid(), Signal::KILL).unwrap();
    }
}

fn split(layout: &Layout) -> exn::Result<(), Error> {
    die("split: nothing done");
    let (list, each) = (layout.root().join("list"), layout.root().join("each"));
    let failed = || Error::Keep { path: each.clone() };
    if list.exists() {
        std::fs::create_dir_all(&each).or_raise(failed)?;
        for name in std::fs::read_to_string(&list).or_raise(failed)?.lines() {
            disk::whole::replace(&each.join(name), name.as_bytes()).or_raise(failed)?;
            die("split: one of two");
        }
        std::fs::remove_file(list).or_raise(failed)?;
    }
    die("split: all done");
    Ok(())
}

fn moved(layout: &Layout) -> exn::Result<(), Error> {
    die("moved: nothing done");
    let (from, to) = (layout.root().join("each"), layout.root().join("names"));
    let failed = || Error::Keep { path: to.clone() };
    std::fs::create_dir_all(&to).or_raise(failed)?;
    if from.exists() {
        for entry in from.read_dir_utf8().or_raise(failed)? {
            let entry = entry.or_raise(failed)?;
            std::fs::rename(entry.path(), to.join(entry.file_name())).or_raise(failed)?;
            die("moved: one of two");
        }
        std::fs::remove_dir(from).or_raise(failed)?;
    }
    die("moved: all done");
    Ok(())
}

/// A folder of the first layout.
fn old(temp: &tempfile::TempDir) -> Layout {
    let root = Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
    std::fs::create_dir_all(root.join("keys")).unwrap();
    std::fs::write(root.join("list"), "wren\nheron\n").unwrap();
    std::fs::write(root.join("layout"), r#"{"layout":1}"#).unwrap();
    Layout::new(root)
}

fn all(root: &Utf8Path) -> BTreeMap<String, String> {
    let (mut all, mut left) = (BTreeMap::new(), vec![root.to_owned()]);
    while let Some(folder) = left.pop() {
        for entry in folder.read_dir_utf8().unwrap() {
            let path = entry.unwrap().into_path();
            if path.is_dir() {
                left.push(path);
            } else {
                all.insert(path.strip_prefix(root).unwrap().to_string(), std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    all
}

fn number(layout: &Layout) -> String {
    std::fs::read_to_string(layout.root().join("layout")).unwrap()
}

/// What the process that is killed does; by itself it has nothing to do.
#[test]
fn the_one_that_is_killed() {
    if let Some(root) = told(ROOT) {
        TWO.bring(&Layout::new(root)).unwrap();
    }
}

#[test]
fn a_server_killed_at_any_point_of_an_upgrade_is_finished_by_the_next() {
    let whole = tempfile::tempdir().unwrap();
    let layout = old(&whole);
    TWO.bring(&layout).unwrap();
    let done = all(layout.root());
    assert_eq!(number(&layout), r#"{"layout":3}"#);
    assert_eq!((done["names/wren"].as_str(), done["names/heron"].as_str(), done.len()), ("wren", "heron", 4));
    for (at, left) in [
        ("split: nothing done", r#"{"layout":1,"to":2}"#),
        ("split: one of two", r#"{"layout":1,"to":2}"#),
        ("split: all done", r#"{"layout":1,"to":2}"#),
        ("moved: nothing done", r#"{"layout":2,"to":3}"#),
        ("moved: one of two", r#"{"layout":2,"to":3}"#),
        ("moved: all done", r#"{"layout":2,"to":3}"#),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let layout = old(&temp);
        let mut child = Command::new(std::env::current_exe().unwrap());
        child.args(["--exact", "layout::upgrade::tests::the_one_that_is_killed"]);
        let ended = child.env(ROOT, layout.root()).env(AT, at).output().unwrap();
        assert_eq!(ended.status.signal(), Some(Signal::KILL.as_raw()), "{at}: {ended:?}");
        assert_eq!(number(&layout), left, "{at}");
        // Between two layouts it is no server's from before: not even one of the layout it came from.
        let refused = NONE.bring(&layout).unwrap_err();
        assert!(matches!(*refused, Error::Newer { known: 1, .. }), "{at}: {refused:?}");
        TWO.bring(&layout).unwrap();
        assert_eq!(all(layout.root()), done, "{at}");
    }
}

#[test]
fn an_upgrade_that_fails_is_done_over_by_the_next_start() {
    const FAILS: Upgrades = Upgrades(&[Upgrade {
        what: "nothing, yet",
        run: |layout| exn::bail!(Error::Keep { path: layout.root().to_owned() }),
    }]);
    let temp = tempfile::tempdir().unwrap();
    let layout = old(&temp);
    let failed = FAILS.bring(&layout).unwrap_err();
    assert_eq!(*failed, Error::Upgrade { path: layout.root().to_owned(), layout: 2 });
    assert_eq!(number(&layout), r#"{"layout":1,"to":2}"#);
    TWO.bring(&layout).unwrap();
    assert_eq!(number(&layout), r#"{"layout":3}"#);
}

#[test]
fn a_new_folder_gets_the_highest_number_and_no_upgrade() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
    assert_eq!(TWO.outlook(&layout).unwrap(), Outlook::Same { layout: 3 });
    TWO.bring(&layout).unwrap();
    assert_eq!(number(&layout), r#"{"layout":3}"#);
    assert!(!layout.root().join("names").exists());
}

#[test]
fn an_older_folder_is_left_as_it_is_until_a_server_starts_on_it() {
    let temp = tempfile::tempdir().unwrap();
    let layout = old(&temp);
    let changes = vec!["a list becomes a file each", "those files move to `names`"];
    assert_eq!(TWO.outlook(&layout).unwrap(), Outlook::Forward { from: 1, to: 3, changes });
    assert_eq!(
        TWO.outlook(&layout).unwrap().to_string(),
        "layout 1: the next start brings it to 3; a list becomes a file each; those files move to `names`"
    );
    let refused = TWO.settled(&layout).unwrap_err();
    assert_eq!(*refused, Error::Older { path: layout.root().to_owned(), layout: 1, known: 3 });
    assert_eq!(number(&layout), r#"{"layout":1}"#);
    // Of the first layout there is nothing to bring forward, and a command does its work.
    NONE.settled(&layout).unwrap();
}

#[test]
fn a_newer_folder_is_refused_and_nothing_is_written_in_it() {
    let temp = tempfile::tempdir().unwrap();
    let layout = old(&temp);
    std::fs::write(layout.root().join("layout"), r#"{"layout":9,"something":"of later"}"#).unwrap();
    let before = all(layout.root());
    let newer = Error::Newer { path: layout.root().to_owned(), layout: 9, known: 1 };
    assert_eq!(*layout.claim().unwrap_err(), newer);
    assert_eq!(*layout.settled().unwrap_err(), newer);
    assert_eq!(layout.outlook().unwrap(), Outlook::Newer { layout: 9, known: 1 });
    assert_eq!(all(layout.root()), before);
    assert!(!layout.labels().exists());
}

#[test]
fn a_number_that_cannot_be_read_is_not_taken_for_the_first() {
    let temp = tempfile::tempdir().unwrap();
    let layout = old(&temp);
    for text in ["", "1", r#"{"layout":0}"#, r#"{"layout":"2"}"#] {
        std::fs::write(layout.root().join("layout"), text).unwrap();
        let refused = layout.claim().unwrap_err();
        assert_eq!(*refused, Error::Illegible { path: layout.root().join("layout") }, "{text}");
    }
}
