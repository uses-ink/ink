use model::Change;

use super::{Desk, path};

#[test]
fn whoever_sends_is_told_once_of_what_came_through_them_and_of_nothing_else() {
    let mut desk = Desk::new();
    let first = std::sync::Arc::clone(&desk.inbox);
    desk.send("old.md", "1").unwrap();
    desk.inbox = std::sync::Arc::new(first.only(|| true));
    desk.send("old.md", "2").unwrap();
    desk.send("new.md", "1").unwrap();
    desk.send("new.md", "2").unwrap();
    desk.send("notes/a.md", "1").unwrap();
    desk.inbox.rename(&path("notes"), &path("posts"), false).unwrap();
    let told = desk.inbox.untold();
    let told: Vec<_> = told.iter().map(|(path, change)| (path.as_str(), *change)).collect();
    let new = |name| (name, Change::New);
    assert_eq!(told, [new("new.md"), new("notes/a.md"), ("old.md", Change::Changed), new("posts")]);
    assert!(desk.inbox.untold().is_empty());
    assert_eq!(first.untold().into_keys().collect::<Vec<_>>(), [path("old.md")], "the others hear of theirs");
}
