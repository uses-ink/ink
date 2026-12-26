//! Who lost their computer has no file of its key: what `keys` lists is all it takes.

use crate::{KEY, server};

#[test]
fn a_key_is_removed_as_it_is_listed() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    let done = |words: &[&str]| {
        let done = server(&folder, words).output().unwrap();
        (done.status.code(), String::from_utf8(done.stdout).unwrap() + &String::from_utf8(done.stderr).unwrap())
    };
    assert_eq!(done(&["keys", "add", "wren", "wren.pub"]).0, Some(0));
    let (_, list) = done(&["keys"]);
    let print = list.split_whitespace().nth(1).unwrap();
    let (code, said) = done(&["keys", "remove", &print[..print.len() - 3]]);
    assert!(code == Some(2) && said.contains("length invalid"), "one cut short is not taken for a file: {said}");
    assert_eq!(done(&["keys"]).1, list);
    assert_eq!(done(&["keys", "remove", print]), (Some(0), format!("{print} is removed\n")));
    let (code, said) = done(&["keys", "remove", print]);
    assert!(code == Some(2) && said.contains("server.stranger"), "{code:?} {said}");
}
