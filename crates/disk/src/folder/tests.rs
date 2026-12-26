// Links, pipes, sockets and names that are no text.
#[cfg(unix)]
mod strange;

use camino::Utf8PathBuf;
use site::{Limits, Scan, Tree};

use super::Folder;
use crate::Error;

const LIMITS: Limits = Limits {
    files: 9,
    file_bytes: 99,
    total_bytes: 999,
    folders: 9,
    depth: 9,
    front: 99,
    code: 99,
    math: 99,
    text: 99,
    notes: 9,
    list: std::num::NonZeroUsize::MAX,
    output: 0,
    search: 0,
};

struct Place {
    _temp: tempfile::TempDir,
    root: Utf8PathBuf,
}

impl Place {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().join("notes")).unwrap();
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.with_file_name("secret.md"), "secret").unwrap();
        Self { _temp: temp, root }
    }

    fn read(&self) -> exn::Result<Tree, Error> {
        Folder::new(&self.root).read(Scan::new(LIMITS))
    }
}

#[test]
fn files_come_in_order_with_their_folders() {
    let place = Place::new();
    std::fs::create_dir_all(place.root.join("b/c")).unwrap();
    for name in ["z.md", "b/c/x.md", "b/a.md", "a.md"] {
        std::fs::write(place.root.join(name), name).unwrap();
    }
    let tree = place.read().unwrap();
    let files: Vec<_> = tree.iter().map(|(path, blob)| (path.to_string(), blob.bytes.to_vec())).collect();
    assert_eq!(files, ["a.md", "b/a.md", "b/c/x.md", "z.md"].map(|name| (name.to_owned(), name.into())));
}

#[test]
fn a_name_a_mac_keeps_apart_is_read_composed() {
    let place = Place::new();
    std::fs::write(place.root.join("cafe\u{301}.md"), "x").unwrap();
    let tree = place.read().unwrap();
    let names: Vec<_> = tree.iter().map(|(path, _)| path.to_string()).collect();
    assert_eq!(names, ["caf\u{e9}.md"]);
}

#[test]
fn a_folder_past_the_count_is_refused() {
    let place = Place::new();
    for n in 0..9 {
        std::fs::write(place.root.join(format!("{n}.md")), "x").unwrap();
    }
    assert!(place.read().is_ok());
    std::fs::write(place.root.join("9.md"), "x").unwrap();
    assert!(matches!(&*place.read().unwrap_err(), Error::Refused { .. }));
}

// Windows says of a path under a file that it is not there.
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_looked_at_is_not_called_missing() {
    let place = Place::new();
    let secret = place.root.with_file_name("secret.md");
    assert!(matches!(&*Folder::new(secret.join("in")).check().unwrap_err(), Error::Read { .. }));
    assert!(matches!(&*Folder::new(secret).check().unwrap_err(), Error::File { .. }));
}

// Only linux says enough of a file to take it for what it was.
#[cfg(target_os = "linux")]
#[test]
fn a_folder_that_lasts_reads_a_file_again_once_it_was_changed_however_that_was_hidden() {
    let place = Place::new();
    let (same, edited) = (place.root.join("a.md"), place.root.join("b/c.md"));
    std::fs::create_dir(place.root.join("b")).unwrap();
    std::fs::write(&same, "same").unwrap();
    std::fs::write(&edited, "one").unwrap();
    let mut folder = Folder::new(&place.root).lasting();
    let mut read = || {
        let tree = folder.read(Scan::new(LIMITS)).unwrap();
        ["a.md", "b/c.md"].map(|path| tree.get(&path.parse().unwrap()).unwrap().clone())
    };
    // Until the clock that stamps files has gone on, what was written just now is read again.
    assert!((0..1_000_000).any(|_| settled(&same) && settled(&edited)));
    let ([first, _], [again, _]) = (read(), read());
    assert!(std::sync::Arc::ptr_eq(&first.bytes, &again.bytes), "a file that is the same is not read again");
    let date = std::fs::metadata(&edited).unwrap().modified().unwrap();
    std::fs::write(&edited, "two").unwrap();
    std::fs::File::options().write(true).open(&edited).unwrap().set_modified(date).unwrap();
    assert_eq!(&*read()[1].bytes, b"two", "as long as before, and with its old date");
    std::fs::remove_file(&edited).unwrap();
    assert_eq!(folder.read(Scan::new(LIMITS)).unwrap().iter().count(), 1);
}

#[cfg(target_os = "linux")]
fn settled(path: &camino::Utf8Path) -> bool {
    let dir = cap_std::fs::Dir::open_ambient_dir(path.parent().unwrap(), cap_std::ambient_authority()).unwrap();
    super::Stamp::of(&dir.metadata(path.file_name().unwrap()).unwrap()).is_some_and(super::Stamp::settled)
}

#[test]
fn a_file_changed_right_after_it_was_read_is_never_taken_for_what_it_was() {
    let place = Place::new();
    let mut folder = Folder::new(&place.root).lasting();
    for n in 0..500_u32 {
        let text = format!("{n:04}");
        std::fs::write(place.root.join("a.md"), &text).unwrap();
        let tree = folder.read(Scan::new(LIMITS)).unwrap();
        assert_eq!(&*tree.get(&"a.md".parse().unwrap()).unwrap().bytes, text.as_bytes());
    }
}

#[test]
fn a_folder_of_more_files_than_are_read_at_once_comes_whole_and_in_order() {
    let (place, most) = (Place::new(), Folder::ONCE + 7);
    for n in 0..most {
        std::fs::write(place.root.join(format!("{n:04}.md")), n.to_string()).unwrap();
    }
    let read = |total_bytes| {
        let limits = Limits { files: most, total_bytes, ..LIMITS };
        Folder::new(&place.root).read(Scan::new(limits))
    };
    let whole: u64 = (0..most).map(|n| n.to_string().len() as u64).sum();
    let tree = read(whole).unwrap();
    assert!(tree.iter().enumerate().all(|(n, (_, blob))| *blob.bytes == *n.to_string().as_bytes()));
    assert_eq!(tree.iter().count(), most);
    assert!(matches!(&*read(whole - 1).unwrap_err(), Error::Refused { .. }));
}
