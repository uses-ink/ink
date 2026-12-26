use std::os::unix::fs::{MetadataExt as _, symlink};

use camino::{Utf8Path, Utf8PathBuf};

use super::Snapshot;
use crate::whole;

/// An empty scratch and a folder with these files.
fn folder(files: &[&str]) -> (tempfile::TempDir, Utf8PathBuf, Utf8PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    let (scratch, from) = (root.join("scratch"), root.join("from"));
    std::fs::create_dir(&scratch).unwrap();
    std::fs::create_dir(&from).unwrap();
    for file in files {
        let path = from.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, file).unwrap();
    }
    (temp, scratch, from)
}

fn read(snapshot: &Snapshot, path: &str) -> Option<String> {
    std::fs::read_to_string(snapshot.path().join(path)).ok()
}

#[test]
fn what_is_renamed_or_sent_while_it_is_walked_is_in_it() {
    let (_temp, scratch, from) = folder(&["a", "b", "new/a", "z"]);
    let snapshot = Snapshot::new(&scratch).unwrap();
    let mut done = false;
    let each = &mut |path: &std::path::Path| {
        if path.ends_with("new/a") && !done {
            done = true;
            // The walk is past `z` and not yet at `a`: its new name is behind it.
            std::fs::rename(from.join("a"), from.join("y")).unwrap();
            // A new file takes the place of one that was taken, as an upload does.
            std::fs::write(from.join("next"), "newer").unwrap();
            std::fs::rename(from.join("next"), from.join("z")).unwrap();
        }
    };
    snapshot.watched(&from, Utf8Path::new("wren/folder"), each).unwrap();
    assert_eq!(read(&snapshot, "wren/folder/y").as_deref(), Some("a"));
    assert_eq!(read(&snapshot, "wren/folder/z").as_deref(), Some("newer"));
    assert_eq!(read(&snapshot, "wren/folder/b").as_deref(), Some("b"));
    assert!(!snapshot.path().join("next").exists());
}

#[test]
fn a_name_that_changes_from_a_file_to_a_folder_and_back_is_taken_as_it_is_last() {
    let (_temp, scratch, from) = folder(&["one", "two/in"]);
    let snapshot = Snapshot::new(&scratch).unwrap();
    let mut done = false;
    let each = &mut |_: &std::path::Path| {
        if !done {
            done = true;
            std::fs::remove_file(from.join("one")).unwrap();
            std::fs::create_dir(from.join("one")).unwrap();
            std::fs::write(from.join("one/in"), "folder").unwrap();
            std::fs::remove_dir_all(from.join("two")).unwrap();
            std::fs::write(from.join("two"), "file").unwrap();
        }
    };
    snapshot.watched(&from, Utf8Path::new("folder"), each).unwrap();
    assert_eq!(read(&snapshot, "folder/one/in").as_deref(), Some("folder"));
    assert_eq!(read(&snapshot, "folder/two").as_deref(), Some("file"));
}

#[test]
fn refs_are_taken_before_the_objects_they_name() {
    let (_temp, scratch, from) = folder(&["HEAD", "objects/ab", "packed-refs", "refs/main"]);
    let snapshot = Snapshot::new(&scratch).unwrap();
    let mut order = Vec::new();
    snapshot.watched(&from, Utf8Path::new("repo"), &mut |path| order.push(path.display().to_string())).unwrap();
    assert_eq!(order[..4], ["refs/main", "packed-refs", "objects/ab", "HEAD"]);
}

#[test]
fn a_link_is_taken_as_a_link_and_not_followed() {
    let (_temp, scratch, from) = folder(&["a"]);
    let secret = scratch.parent().unwrap().join("secret");
    std::fs::create_dir(&secret).unwrap();
    std::fs::write(secret.join("key"), "key").unwrap();
    symlink(&secret, from.join("out")).unwrap();
    symlink(secret.join("key"), from.join("key")).unwrap();
    let snapshot = Snapshot::new(&scratch).unwrap();
    snapshot.take(&from, Utf8Path::new("folder")).unwrap();
    for name in ["folder/out", "folder/key"] {
        assert!(snapshot.path().join(name).symlink_metadata().unwrap().is_symlink(), "{name}");
    }
    // Nor one that is the folder itself.
    snapshot.take(&from.join("out"), Utf8Path::new("whole")).unwrap();
    assert!(snapshot.path().join("whole").symlink_metadata().unwrap().is_symlink());
}

#[test]
fn it_holds_the_same_files_outlasts_a_sweep_and_goes_when_closed() {
    let (_temp, scratch, from) = folder(&["a"]);
    let snapshot = Snapshot::new(&scratch).unwrap();
    snapshot.take(&from, Utf8Path::new("folder")).unwrap();
    snapshot.take(&from.join("gone"), Utf8Path::new("gone")).unwrap();
    let ino = |path: &std::path::Path| path.metadata().unwrap().ino();
    assert_eq!(ino(&snapshot.path().join("folder/a")), ino(from.join("a").as_std_path()));
    std::fs::remove_dir_all(&from).unwrap();
    whole::sweep(&scratch).unwrap();
    assert_eq!(read(&snapshot, "folder/a").as_deref(), Some("a"));
    assert!(!snapshot.path().join("gone").exists());
    snapshot.close().unwrap();
    assert_eq!(scratch.read_dir_utf8().unwrap().count(), 0);
}
