use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;

use camino::Utf8PathBuf;
use rustix::fs::{CWD, Mode, OFlags, mkdirat, openat};

use super::{Raze, clear, raze};

#[test]
fn a_folder_goes_however_deep_it_is_and_whoever_it_was_shut_to() {
    let temp = tempfile::tempdir().unwrap();
    let top = Utf8PathBuf::from_path_buf(temp.path().join("top")).unwrap();
    std::fs::create_dir_all(top.join("shut/in")).unwrap();
    for file in ["a", "shut/b", "shut/in/c"] {
        std::fs::write(top.join(file), "x").unwrap();
    }
    // The names that lifted folders would get.
    std::fs::create_dir_all(top.join("0/0/0")).unwrap();
    std::fs::write(top.join("1"), "x").unwrap();
    std::os::unix::fs::symlink(temp.path(), top.join("shut/link")).unwrap();
    // Deeper than a path may be long, a thread's stack holds, or a process may have files open.
    let mut at = openat(CWD, top.as_std_path(), OFlags::DIRECTORY, Mode::empty()).unwrap();
    for _ in 0..10_000 {
        mkdirat(&at, "d", Mode::RWXU).unwrap();
        at = openat(&at, "d", OFlags::DIRECTORY, Mode::empty()).unwrap();
    }
    for shut in ["shut/in", "shut", ""] {
        std::fs::set_permissions(top.join(shut), Permissions::from_mode(0o000)).unwrap();
    }
    std::fs::write(temp.path().join("beside"), "x").unwrap();
    raze(&top).unwrap();
    assert!(!top.exists() && temp.path().join("beside").exists());
    std::os::unix::fs::symlink(temp.path(), &top).unwrap();
    raze(&top).unwrap();
    assert!(!top.is_symlink() && temp.path().join("beside").exists());
    assert_eq!(raze(&top).unwrap_err().kind(), std::io::ErrorKind::NotFound);
}

/// Whether a folder so many deep was moved before it was deleted: that needs room, which a full disk has none of.
#[cfg(target_os = "linux")]
#[test]
fn only_what_lies_deep_is_lifted() {
    use std::os::fd::AsRawFd as _;
    let lifted = |deep: usize| {
        let temp = tempfile::tempdir().unwrap();
        let top = Utf8PathBuf::from_path_buf(temp.path().canonicalize().unwrap().join("top")).unwrap();
        let folder = top.join(vec!["d"; deep].join("/"));
        std::fs::create_dir_all(&folder).unwrap();
        let open = std::fs::File::open(&folder).unwrap();
        raze(&top).unwrap();
        // The system knows by which name it was deleted.
        let last = std::fs::read_link(format!("/proc/self/fd/{}", open.as_raw_fd())).unwrap();
        last != *format!("{folder} (deleted)")
    };
    assert!(!lifted(Raze::DEEP));
    assert!(lifted(Raze::DEEP + 1));
}

#[test]
fn a_folder_that_is_cleared_stays_with_the_one_file_to_keep() {
    let temp = tempfile::tempdir().unwrap();
    let top = Utf8PathBuf::from_path_buf(temp.path().join("top")).unwrap();
    std::fs::create_dir_all(top.join("in/pack/in")).unwrap();
    for file in ["pack", "other", "in/pack/a"] {
        std::fs::write(top.join(file), "x").unwrap();
    }
    let left = || top.read_dir_utf8().unwrap().map(|entry| entry.unwrap().file_name().to_owned()).collect::<Vec<_>>();
    clear(&top, Some("pack")).unwrap();
    assert_eq!(left(), ["pack"]);
    // What only has its name is not it.
    std::fs::remove_file(top.join("pack")).unwrap();
    std::os::unix::fs::symlink(temp.path(), top.join("pack")).unwrap();
    clear(&top, Some("pack")).unwrap();
    assert!(left().is_empty() && temp.path().exists());
    std::fs::create_dir(top.join("pack")).unwrap();
    clear(&top, Some("pack")).unwrap();
    assert_eq!(left().len(), 0);
}
