//! A key that is pasted in place of the name of its file.

use crate::{KEY, server};

#[test]
fn a_key_is_taken_as_it_was_pasted() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("wren at home.pub"), KEY).unwrap();
    let done = |words: &[&str]| {
        let done = server(&folder, words).output().unwrap();
        (done.status.code(), String::from_utf8(done.stdout).unwrap() + &String::from_utf8(done.stderr).unwrap())
    };
    let (code, said) = done(&["keys", "add", "wren", KEY]);
    assert!(code == Some(0) && said.ends_with(" publishes as wren\n"), "{said}");
    assert_eq!(done(&["keys", "remove", "wren at home.pub"]).0, Some(0), "blanks alone make no key of a name");
    let (code, said) = done(&["keys", "add", "wren", &KEY[..40]]);
    assert!(code == Some(2) && !said.contains("server.file"), "one cut short is not taken for a file: {said}");
    assert_eq!(done(&["keys", "add", "wren", KEY]).0, Some(0));
    assert_eq!(done(&["keys", "remove", KEY]).0, Some(0));
}
