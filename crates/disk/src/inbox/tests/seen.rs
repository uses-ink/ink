use std::os::unix::fs::PermissionsExt as _;

use model::Place;

use super::{Desk, path};

#[test]
fn all_that_is_in_it_is_listed_at_any_depth() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    desk.send("notes/b.md", "four").unwrap();
    let all = desk.inbox.all().unwrap();
    let sizes: Vec<(&str, u64)> =
        all.iter().filter(|(_, found)| !found.folder).map(|(path, found)| (path.as_str(), found.bytes)).collect();
    assert_eq!(sizes, [("a.md", 3), ("notes/b.md", 4)]);
}

#[test]
fn it_stands_until_it_is_shut_or_another_folder_is_in_its_place() {
    let desk = Desk::new();
    let files = desk.root.join("files");
    assert!(desk.inbox.stands(&files));
    std::fs::rename(&files, desk.root.join("moved")).unwrap();
    assert!(!desk.inbox.stands(&files));
    std::fs::create_dir(&files).unwrap();
    assert!(!desk.inbox.stands(&files), "one of the same name is another");
    let desk = Desk::new();
    desk.inbox.shut();
    assert!(!desk.inbox.stands(&desk.root.join("files")));
}

#[test]
fn a_file_being_written_can_be_read_back_and_keeps_the_date_it_was_given() {
    let desk = Desk::new();
    let mut draft = desk.inbox.draft(&path("a.md")).unwrap();
    draft.write(0, b"bread").unwrap();
    let mut bytes = [0; 8];
    assert_eq!(draft.read(1, &mut bytes).unwrap(), 4);
    assert_eq!(&bytes[..4], b"read");
    let date = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    draft.date(date).unwrap();
    draft.keep().unwrap();
    assert_eq!(desk.inbox.find(&Place::At(path("a.md"))).unwrap().changed, Some(date));
}

#[test]
fn a_folder_whose_files_cannot_be_looked_at_is_not_an_empty_one() {
    let desk = Desk::new();
    desk.send("notes/a.md", "one").unwrap();
    let may = |mode| {
        std::fs::set_permissions(desk.root.join("files/notes"), std::fs::Permissions::from_mode(mode)).unwrap();
    };
    may(0o400);
    let list = desk.inbox.list(&Place::At(path("notes")));
    may(0o700);
    assert!(list.is_err(), "{list:?}");
}
