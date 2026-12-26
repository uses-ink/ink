use super::{Desk, path};
use crate::Inbox;

#[test]
fn a_build_is_due_from_a_change_until_one_that_read_it_is_done() {
    let desk = Desk::new();
    let due = || desk.root.join("due").exists();
    assert!(desk.inbox.remove(&path("gone")).is_err() && !due(), "nothing changed");
    let changes: [&dyn Fn(); 5] = [
        &|| desk.send("a", "a").unwrap(),
        &|| desk.inbox.rename(&path("a"), &path("b"), false).unwrap(),
        &|| desk.inbox.remove(&path("b")).unwrap(),
        &|| desk.inbox.folder(&path("c")).unwrap(),
        &|| desk.inbox.clear(&path("c")).unwrap(),
    ];
    for change in changes {
        change();
        assert!(due());
        let _ = desk.inbox.begin();
        assert!(due(), "it is not done");
        desk.inbox.built().unwrap();
        assert!(!due());
    }
    let _ = desk.inbox.begin();
    desk.send("a", "late").unwrap();
    desk.inbox.built().unwrap();
    assert!(due(), "the build may not have seen it");
}

#[test]
fn a_site_stands_until_the_folder_changes_again() {
    let desk = Desk::new();
    let mark = desk.root.join("due");
    let stood = || Inbox::stood(&mark).unwrap();
    desk.send("a", "a").unwrap();
    assert!(!stood());
    desk.inbox.stand().unwrap();
    assert!(!stood(), "no build has read it");
    let _ = desk.inbox.begin();
    desk.inbox.stand().unwrap();
    assert!(stood());
    desk.inbox.remove(&path("a")).unwrap();
    assert!(!stood(), "what is gone may be on the site");
    let _ = desk.inbox.begin();
    desk.inbox.built().unwrap();
    desk.inbox.stand().unwrap();
    assert!(!mark.exists(), "none is due");
}
