use std::sync::Arc;

use disk::{Inbox, Places, Room};
use tokio::runtime::Builder;

use super::{Fetch, Place, Supply};

/// What a client is sent that answers each thing so, of a folder with these files in it, put there behind ink's back.
fn sent(files: &[&str], places: &[&str], answers: &[u8]) -> (std::io::Result<bool>, String) {
    let temp = tempfile::tempdir().unwrap();
    let within = camino::Utf8Path::from_path(temp.path()).unwrap();
    let room = Room { files: 99, file_bytes: 1000, total_bytes: 3000, changes: std::num::NonZeroUsize::MIN, spare: 0 };
    let inbox = Arc::new(Inbox::open(Places::under(within), room).unwrap());
    for name in files {
        let path = within.join("files").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "hi").unwrap();
    }
    let places = places.iter().map(|place| Place::typed(place).unwrap()).collect();
    let (fetch, mut to) = (Fetch { places, folders: true, times: false }, Vec::new());
    let whole = "wren".parse().unwrap();
    let runtime = Builder::new_multi_thread().worker_threads(1).build().unwrap();
    let ended = runtime.block_on(Supply::new(inbox, fetch, whole, 100, answers, &mut to).run());
    (ended, String::from_utf8(to).unwrap())
}

#[test]
fn a_name_never_leads_out_of_where_it_is_put_nor_ends_its_line() {
    let hostile = ["a\nC0644 2 .bashrc", "b\\..\\c", "d\u{202e}e", "f\u{1b}[2J", "ok.md", "in/ok.md"];
    let (ended, sent) = sent(&hostile, &["/"], &[0; 99]);
    assert!(ended.unwrap());
    assert_eq!(sent, "D0755 0 wren\nD0755 0 in\nC0644 2 ok.md\nhi\0E\nC0644 2 ok.md\nhi\0E\n");
}

#[test]
fn what_the_client_does_not_take_is_left_out_and_the_rest_goes_on() {
    let (ended, left) = sent(&["in/a.md", "b.md"], &["in", "b.md"], b"\0\x01no room\n\0\0");
    assert_eq!((ended.unwrap(), left.as_str()), (false, "D0755 0 in\nC0644 2 b.md\nhi\0"));
    let (ended, left) = sent(&["a.md"], &["a.md"], b"\0\x02that is all\n");
    assert_eq!((ended.is_err(), left.as_str()), (true, "C0644 2 a.md\n"));
}

#[test]
fn one_that_leaves_once_it_has_everything_has_everything() {
    assert!(sent(&["a.md"], &["a.md"], b"\0\0").0.unwrap());
    assert!(sent(&["a.md"], &["a.md"], b"\0").0.is_err());
}

#[test]
fn a_star_is_looked_up_in_the_folder_it_is_in() {
    let files = ["a.md", "b.md", "c.txt", ".d.md", "in/e.md", "in/deep/f.md"];
    let (ended, all) = sent(&files, &["*.md", "in/*.md"], &[0; 99]);
    assert!(ended.unwrap());
    assert_eq!(all, "C0644 2 a.md\nhi\0C0644 2 b.md\nhi\0C0644 2 e.md\nhi\0");
    let (ended, folder) = sent(&files, &["i*"], &[0; 99]);
    assert!(ended.unwrap());
    assert!(folder.starts_with("D0755 0 in\nD0755 0 deep\n"), "{folder}");
    // One that is called so is the one that is meant.
    assert_eq!(sent(&["a*.md", "ab.md"], &["a*.md"], &[0; 99]).1, "C0644 2 a*.md\nhi\0");
    for none in ["*.png", "gone/*", "*/e.md"] {
        let (ended, missed) = sent(&files, &[none], &[0; 99]);
        assert!(!ended.unwrap());
        assert!(missed.starts_with('\x01') && missed.contains(none), "{missed:?}");
    }
}
