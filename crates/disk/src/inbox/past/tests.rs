use camino::Utf8PathBuf;

use super::Past;

/// The files, then what is kept, after mending what these folders were left as.
fn mended(left: &[&str]) -> [Option<String>; 2] {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    for name in left {
        std::fs::create_dir_all(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("a"), name).unwrap();
    }
    let past = Past::at(&root.join("before"), &root.join("aside"));
    past.mend(&root.join("files")).unwrap();
    let mut names: Vec<_> = std::fs::read_dir(root.join("before")).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.retain(|name| name != "kept" && name != "older");
    assert!(names.is_empty(), "{names:?}");
    ["files", "before/kept"].map(|name| std::fs::read_to_string(root.join(name).join("a")).ok())
}

#[test]
fn wherever_a_swap_stops_no_file_is_lost() {
    let is = |files: &str, kept: Option<&str>| [Some(files.to_owned()), kept.map(str::to_owned)];
    assert_eq!(mended(&["aside", "before/kept"]), is("aside", Some("before/kept")));
    assert_eq!(mended(&["files", "aside"]), is("files", Some("aside")));
    // The last one was on its way to the older ones, or there already.
    assert_eq!(mended(&["files", "before/older/3", "before/next"]), is("files", Some("before/older/3")));
    // One copy taking the place of another.
    assert_eq!(mended(&["files", "aside", "before/next"]), is("files", Some("aside")));
    assert_eq!(mended(&["files", "aside", "before/kept"]), is("files", Some("before/kept")));
    assert_eq!(mended(&["files", "before/kept", "before/next"]), is("files", Some("before/kept")));
}

#[test]
fn what_was_set_aside_by_nobody_knows_whom_is_kept_and_does_not_stop_the_next_change() {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    for name in ["files", "before/kept", "aside/a", "before/next/a"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
    let past = Past::at(&root.join("before"), &root.join("aside"));
    past.begin(&root.join("files")).unwrap().write("b", "new").unwrap();
    assert!(root.join("aside/a").exists(), "nobody knows whose newest files these are");
    past.end().unwrap();
    assert_eq!(past.open().unwrap().read_to_string("b").unwrap(), "new");
}
