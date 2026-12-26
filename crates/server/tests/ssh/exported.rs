//! What somebody who pushed gets back from the tar their host makes.

use std::process::Command;

use crate::blog::{blog, push, taken};

#[test]
fn the_tar_has_their_folder_as_sent_and_a_repository_git_clones() {
    let town = blog(&[("notes/a.md", "One.\n"), ("README", "mine\n")]);
    taken(&push(&town, &["main"]));
    let mut export = Command::new(env!("CARGO_BIN_EXE_ink-server"));
    let done = export
        .args(["writers", "export", "wren"])
        .env_clear()
        .env("INK_ROOT", format!("{}/ink", town.root()))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let out = tempfile::tempdir().unwrap();
    tar::Archive::new(&done.stdout[..]).unpack(out.path()).unwrap();
    let theirs = out.path().join("wren");
    let read = |path: &str| std::fs::read_to_string(theirs.join(path)).unwrap();
    // Their README is in their folder, and ink's beside it.
    assert_eq!((read("folder/notes/a.md"), read("folder/README")), ("One.\n".to_owned(), "mine\n".to_owned()));
    assert!(read("README").contains("git clone repo"));
    let clone = [theirs.join("repo"), out.path().join("blog")].map(|path| path.to_str().unwrap().to_owned());
    let cloned = town.git(".", &["clone", "-q", &clone[0], &clone[1]]);
    assert!(cloned.ok(), "{}", cloned.err);
    for name in ["hi.md", "notes/a.md", "README"] {
        assert_eq!(
            std::fs::read_to_string(out.path().join("blog").join(name)).unwrap(),
            read(&format!("folder/{name}"))
        );
    }
}
