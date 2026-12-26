//! What cannot be read is told, and never taken for something that is not there.

use std::os::unix::fs::PermissionsExt as _;

use super::*;
use crate::dir::held::Held;

/// Does `then` while no one may use the file or folder at `path`.
fn shut<T>(path: &Utf8PathBuf, then: impl FnOnce() -> T) -> T {
    let may = |mode| std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    may(0o000);
    let done = then();
    may(0o700);
    done
}

#[test]
fn a_folder_whose_mark_cannot_be_read_is_not_replaced() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    dir.take(&site()).unwrap();
    let error = shut(&root.join(".ink-site"), || dir.take(&site())).unwrap_err();
    assert!(matches!(*error, Error::Read { .. }), "{error:?}");
    assert!(root.join("index.html").is_file());
}

#[test]
fn what_cannot_be_deleted_or_settled_is_told() {
    let (_temp, root) = scratch();
    assert!(Held::clear(&root).is_ok(), "it is not there");
    std::fs::write(&root, "mine").unwrap();
    assert!(Held::clear(&root).is_err());
    assert!(crate::whole::settle(&root).is_ok());
    assert!(crate::whole::settle(&root.join("under/a/file")).is_err());
}
