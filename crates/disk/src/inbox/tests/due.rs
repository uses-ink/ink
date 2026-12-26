use super::{Desk, path};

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
