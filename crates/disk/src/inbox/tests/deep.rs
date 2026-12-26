use super::{Desk, ROOM, path};
use crate::Error;
use crate::inbox::{Inbox, Room};

/// So many folders, one in the other.
fn nest(name: &str, folders: usize) -> String {
    vec![name; folders].join("/")
}

#[test]
fn no_way_leads_deeper_than_a_stack_can_walk() {
    let desk = Desk::with(Room { files: 200, ..ROOM });
    let deep = |error: exn::Exn<Error>| matches!(*error, Error::Deep { limit: Inbox::DEEPEST, .. });
    let most = nest("a", Inbox::DEEPEST);
    desk.send(&format!("{most}/x.md"), "x").unwrap();
    assert!(deep(desk.send(&format!("{most}/b/x.md"), "x").unwrap_err()));
    desk.inbox.folder(&path(&format!("{most}/c"))).unwrap();
    assert!(deep(desk.inbox.folder(&path(&format!("{most}/c/d"))).unwrap_err()));
    assert!(deep(desk.inbox.folders(&path(&nest("e", Inbox::DEEPEST + 2))).unwrap_err()));
    // Two that are each shallow enough, one put in the other.
    desk.inbox.folders(&path(&nest("f", 20))).unwrap();
    desk.inbox.folders(&path(&nest("g", 20))).unwrap();
    assert!(deep(desk.inbox.rename(&path("f"), &path(&format!("{}/f", nest("g", 20))), false).unwrap_err()));
    desk.inbox.rename(&path("f"), &path("g/f"), false).unwrap();
}
