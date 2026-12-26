use super::{Desk, path};

#[test]
fn one_folder_that_holds_all_is_told_of_while_one_undo_takes_it_back() {
    let desk = Desk::new();
    let step = || {
        let _ = desk.inbox.begin();
        desk.inbox.built().unwrap();
    };
    desk.send("notes/a.md", "one").unwrap();
    assert_eq!(desk.inbox.wrapping(), Some(path("notes")));
    step();
    assert_eq!(desk.inbox.wrapping(), Some(path("notes")));
    desk.send("notes/b.md", "two").unwrap();
    assert_eq!(desk.inbox.wrapping(), None, "an undo would leave the first");
    step();
    assert_eq!(desk.inbox.wrapping(), None);
}
