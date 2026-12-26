//! A folder holding an earlier build is not read again as part of the next one.

#![cfg(test)]

use ink_disk::Folder;
use model::{Fate, Media};
use site::{Limits, Scan};

#[test]
fn an_earlier_build_inside_the_folder_is_not_read_again() {
    let temp = tempfile::tempdir().unwrap();
    let root = camino::Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    std::fs::write(root.join("hello.md"), "# hi").unwrap();
    let limits = Limits {
        files: 100,
        file_bytes: 1 << 20,
        total_bytes: 1 << 24,
        folders: 9,
        depth: 32,
        front: 99,
        code: 99,
        math: 99,
        text: 99,
        notes: 9,
        list: std::num::NonZeroUsize::MAX,
        output: 0,
        search: 0,
    };
    let mut artifacts = model::Artifacts::within(1 << 20);
    artifacts.put(model::Route::file("pic.png"), Media::Png, b"png".to_vec()).unwrap();
    let squeeze = ink_disk::Squeeze { brotli: 1, gzip: 1 };
    ink_disk::Dir::new(root.join("public"), &root, squeeze).take(&artifacts).unwrap();
    let tree = Folder::new(&root).read(Scan::new(limits)).unwrap();
    let names: Vec<_> = tree.iter().map(|(path, _)| path.to_string()).collect();
    assert_eq!(names, ["hello.md"]);
    assert!(tree.report().find("public/").is_some_and(|file| file.fate == Fate::Hidden));
}

#[test]
fn a_file_is_not_taken_for_an_empty_folder() {
    let temp = tempfile::tempdir().unwrap();
    let root = camino::Utf8Path::from_path(temp.path()).unwrap();
    std::fs::write(root.join("notes.md"), "# hi").unwrap();
    let limits = site::Limits {
        files: 1,
        file_bytes: 99,
        total_bytes: 99,
        folders: 9,
        depth: 8,
        front: 99,
        code: 99,
        math: 99,
        text: 99,
        notes: 9,
        list: std::num::NonZeroUsize::MAX,
        output: 0,
        search: 0,
    };
    let error = ink_disk::Folder::new(root.join("notes.md")).read(site::Scan::new(limits)).unwrap_err();
    assert_eq!(model::Coded::code(&*error), "disk.file");
}
