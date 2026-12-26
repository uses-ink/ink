mod again;
mod stopped;
mod unread;

use camino::Utf8PathBuf;
use model::{Artifacts, Media, Route};

use super::{Dir, Squeeze};
use crate::Error;

const CHEAP: Squeeze = Squeeze { brotli: 1, gzip: 1 };

/// What is beside the source once a site is built: windows locks no folder, so a file stays that was held.
const LEFT: &[&str] = if cfg!(windows) { &[".public.lock", "public"] } else { &["public"] };

/// The names in a folder, in order.
fn names(folder: &std::path::Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    names
}

fn site() -> Artifacts {
    let mut artifacts = Artifacts::within(1 << 20);
    artifacts.put(Route::home(), Media::Html, b"<p>hi</p>".to_vec()).unwrap();
    artifacts.put(Route::file("ink/x.woff2"), Media::Woff2, b"font".to_vec()).unwrap();
    artifacts
}

fn scratch() -> (tempfile::TempDir, Utf8PathBuf) {
    // The source is a sibling of the output, as `ink build notes -o public` makes it.
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().join("public")).unwrap();
    (temp, root)
}

#[test]
fn a_site_is_written_with_compressed_copies_of_text_only() {
    let (_temp, root) = scratch();
    Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap();
    assert_eq!(std::fs::read(root.join("index.html")).unwrap(), b"<p>hi</p>");
    assert!(root.join("index.html.br").is_file());
    assert!(root.join("index.html.gz").is_file());
    assert!(root.join("ink/x.woff2").is_file());
    assert!(!root.join("ink/x.woff2.br").exists());
}

#[test]
fn a_second_build_replaces_the_first_whole() {
    let (temp, root) = scratch();
    Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap();
    let mut smaller = Artifacts::within(1 << 20);
    smaller.put(Route::file("robots.txt"), Media::Text, b"x".to_vec()).unwrap();
    Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&smaller).unwrap();
    assert!(!root.join("index.html").exists());
    assert!(root.join("robots.txt").is_file());
    assert_eq!(names(temp.path()), LEFT);
}

#[test]
fn a_folder_ink_did_not_write_is_never_replaced() {
    let (_temp, root) = scratch();
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("thesis.typ"), "mine").unwrap();
    let error = Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap_err();
    assert!(matches!(&*error, Error::Foreign { .. }));
    assert_eq!(std::fs::read_to_string(root.join("thesis.typ")).unwrap(), "mine");
}

#[test]
fn an_output_folder_holding_the_folder_being_built_is_never_replaced() {
    let (_temp, root) = scratch();
    let source = root.join("writings");
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("hello.md"), "# hi").unwrap();
    std::fs::write(root.join(".ink-site"), "").unwrap();
    let error = Dir::new(&root, &source, CHEAP).take(&site()).unwrap_err();
    assert!(matches!(&*error, Error::Holds { .. }));
    assert!(source.join("hello.md").is_file());
    let same = Dir::new(&root, &root, CHEAP).take(&site()).unwrap_err();
    assert!(matches!(&*same, Error::Holds { .. }));
}

#[test]
fn builds_at_once_into_one_folder_each_leave_a_whole_site() {
    let (temp, root) = scratch();
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap());
        }
    });
    assert!(root.join("index.html.gz").is_file() && root.join("ink/x.woff2").is_file());
    assert_eq!(names(temp.path()), LEFT);
}

// Links and modes are unix's: windows asks a right for the one and has not the other.
#[cfg(unix)]
#[test]
fn a_linked_output_folder_stays_a_link() {
    let (_temp, root) = scratch();
    let real = root.with_file_name("real");
    std::fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, &root).unwrap();
    Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap();
    assert!(root.is_symlink() && real.join("index.html").is_file());
}

#[cfg(unix)]
#[test]
fn an_old_site_that_cannot_be_deleted_is_told_and_the_new_one_stands() {
    use std::os::unix::fs::PermissionsExt;
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    assert!(dir.take(&site()).unwrap().is_none());
    let allow = |path: Utf8PathBuf, mode| std::fs::set_permissions(path, PermissionsExt::from_mode(mode)).unwrap();
    allow(root.join("ink"), 0o555);
    let mut other = site();
    other.put(Route::file("robots.txt"), Media::Text, b"x".to_vec()).unwrap();
    let left = dir.take(&other).unwrap().unwrap();
    let next = root.with_file_name(".public.next");
    assert_eq!(*left, Error::Old { path: next.canonicalize_utf8().unwrap() });
    assert!(root.join("index.html").is_file());
    allow(next.join("ink"), 0o755);
}

#[test]
fn a_file_added_to_a_built_site_is_never_deleted() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    dir.take(&site()).unwrap();
    std::fs::write(root.join("ink/thesis.pdf"), "mine").unwrap();
    assert!(matches!(&*dir.take(&site()).unwrap_err(), Error::Foreign { .. }));
    assert!(root.join("ink/thesis.pdf").is_file());
}

#[cfg(unix)]
#[test]
fn a_link_to_nothing_is_refused_by_name() {
    let (_temp, root) = scratch();
    std::os::unix::fs::symlink("nowhere", &root).unwrap();
    let error = Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap_err();
    assert!(matches!(&*error, Error::Link { .. }));
}

#[test]
fn a_file_in_the_place_of_the_site_is_named_as_one() {
    let (_temp, root) = scratch();
    std::fs::write(&root, "mine").unwrap();
    let error = Dir::new(&root, root.with_file_name("notes"), CHEAP).take(&site()).unwrap_err();
    assert!(matches!(&*error, Error::File { .. }));
    assert_eq!(std::fs::read_to_string(&root).unwrap(), "mine");
}
