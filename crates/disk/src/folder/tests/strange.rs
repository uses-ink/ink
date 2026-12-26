use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;

use model::{Code, Fate};

use super::Place;

impl Place {
    fn fate(&self, name: &str) -> Fate {
        self.read().unwrap().report().find(name).unwrap_or_else(|| panic!("no line for {name}")).fate.clone()
    }
}

#[test]
fn a_link_is_refused_and_leads_nowhere() {
    let place = Place::new();
    symlink("../secret.md", place.root.join("a.md")).unwrap();
    symlink("..", place.root.join("up")).unwrap();
    assert_eq!(place.fate("a.md"), Fate::Skipped(Code::FileLink));
    assert_eq!(place.fate("up"), Fate::Skipped(Code::FileLink));
    assert_eq!(place.read().unwrap().iter().count(), 0);
}

// A mac makes no pipe through `rustix`.
#[cfg(target_os = "linux")]
#[test]
fn what_took_a_files_place_since_the_folder_was_listed_is_not_followed_or_waited_for() {
    use site::Scan;

    use super::LIMITS;
    use crate::Folder;

    let place = Place::new();
    let dir = cap_std::fs::Dir::open_ambient_dir(&place.root, cap_std::ambient_authority()).unwrap();
    symlink("../secret.md", place.root.join("a.md")).unwrap();
    symlink("..", place.root.join("up")).unwrap();
    let mode = rustix::fs::Mode::from_raw_mode(0o600);
    rustix::fs::mkfifoat(rustix::fs::CWD, place.root.join("pipe.md").as_std_path(), mode).unwrap();
    let mut scan = Scan::new(LIMITS);
    let folder = Folder::new(&place.root);
    std::fs::write(place.root.join("_real.md"), "x").unwrap();
    symlink("_real.md", place.root.join("b.md")).unwrap();
    for link in ["a.md", "b.md"] {
        folder.files(&dir, vec![(link.into(), None)], &mut scan, None).unwrap();
    }
    assert!(folder.files(&dir, vec![("up/secret.md".into(), None)], &mut scan, None).is_err());
    folder.files(&dir, vec![("pipe.md".into(), None)], &mut scan, None).unwrap();
    let tree = scan.finish();
    assert_eq!(tree.iter().count(), 0);
    for link in ["a.md", "b.md"] {
        assert_eq!(tree.report().find(link).unwrap().fate, Fate::Skipped(Code::FileLink));
    }
    assert_eq!(tree.report().find("pipe.md").unwrap().fate, Fate::Skipped(Code::FileKind));
}

#[test]
fn what_is_no_file_is_said_and_never_waited_for() {
    let place = Place::new();
    let _socket = UnixListener::bind(place.root.join("a.md")).unwrap();
    assert_eq!(place.fate("a.md"), Fate::Skipped(Code::FileKind));
}

// A mac takes no such name onto its disk.
#[cfg(target_os = "linux")]
#[test]
fn a_name_that_is_no_text_is_shown_without_its_escapes() {
    use std::os::unix::ffi::OsStrExt as _;
    let place = Place::new();
    std::fs::write(place.root.as_std_path().join(std::ffi::OsStr::from_bytes(b"\x1b[2J\xff.md")), "x").unwrap();
    assert_eq!(place.fate("\\u{1b}[2J\u{fffd}.md"), Fate::Skipped(Code::FileName));
}
