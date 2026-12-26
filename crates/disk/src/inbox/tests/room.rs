//! What a folder has room for.

use camino::Utf8Path;
use model::Size;

use super::{Desk, Error, Held, path, why};

#[test]
fn a_folder_never_holds_more_than_its_room() {
    let desk = Desk::new();
    assert_eq!(why(desk.send("a.md", "0123456789a")), Error::Big { path: "a.md".into(), limit: Size(10) });
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    assert!(matches!(why(draft.write(u64::MAX, b"x")), Error::Big { .. }));
    assert!(matches!(why(draft.resize(11)), Error::Big { .. }));
    drop(draft);
    desk.send("a.md", "0123456789").unwrap();
    desk.send("b.md", "0123456789").unwrap();
    assert_eq!(why(desk.send("c.md", "0")), Error::Full { limit: Size(20) });
    assert_eq!(desk.held(), (2, 20));
    desk.inbox.remove(&path("a.md")).unwrap();
    for name in ["c", "d", "e", "f", "g"] {
        desk.inbox.folder(&path(name)).unwrap();
    }
    assert_eq!(why(desk.send("h.md", "")), Error::Many { limit: 6 });
    assert_eq!(why(desk.inbox.folder(&path("h"))), Error::Many { limit: 6 });
    desk.inbox.clear(&path("g")).unwrap();
    assert_eq!(why(desk.send("x/h.md", "")), Error::Many { limit: 6 });
    assert_eq!(desk.held(), (5, 10));
}

#[test]
fn what_is_refused_for_want_of_room_leaves_no_folder_behind() {
    let desk = Desk::new();
    let many = Error::Many { limit: 6 };
    assert_eq!(why(desk.send("a/b/c/d/e/f/g.md", "x")), many);
    assert_eq!(why(desk.inbox.folders(&path("a/b/c/d/e/f/g"))), many);
    assert_eq!(desk.held(), (0, 0));
    desk.inbox.folders(&path("a/b/c/d/e/f")).unwrap();
    assert_eq!(desk.held(), (6, 0));
}

#[test]
fn nothing_written_far_on_counts_nothing() {
    let desk = Desk::new();
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.write(3, b"").unwrap();
    draft.keep().unwrap();
    assert_eq!(desk.held(), (1, 0));
}

#[test]
fn a_folder_is_counted_while_its_files_come_and_go() {
    let temp = tempfile::tempdir().unwrap();
    let folder = Utf8Path::from_path(temp.path()).unwrap();
    std::fs::write(folder.join("stays"), "stays").unwrap();
    std::thread::scope(|scope| {
        let moves = scope.spawn(|| {
            for _ in 0..500 {
                std::fs::create_dir_all(folder.join("a/b")).unwrap();
                std::fs::write(folder.join("a/b/goes"), "goes").unwrap();
                std::fs::write(folder.join("goes"), "goes").unwrap();
                std::fs::remove_file(folder.join("goes")).unwrap();
                std::fs::remove_dir_all(folder.join("a")).unwrap();
            }
        });
        while !moves.is_finished() {
            assert!(Held::of(folder).unwrap().bytes >= 5);
        }
    });
    assert_eq!(Held::of(folder).unwrap(), Held { files: 1, bytes: 5 });
}
