use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{Desk, path};
use crate::Error;

#[test]
fn one_who_may_not_any_more_changes_nothing_and_holds_up_nobody_else() {
    let desk = Desk::new();
    desk.send("a.md", "one").unwrap();
    let may = Arc::new(AtomicBool::new(true));
    let asked = Arc::clone(&may);
    let theirs = Arc::new(desk.inbox.only(move || asked.load(Ordering::Relaxed)));
    let mut half = theirs.draft(&path("b.md")).unwrap();
    half.write(0, b"two").unwrap();
    theirs.folder(&path("c")).unwrap();
    may.store(false, Ordering::Relaxed);
    let refused = [
        half.keep(),
        theirs.draft(&path("d.md")).map(drop),
        theirs.folder(&path("d")),
        theirs.folders(&path("d/e")),
        theirs.remove(&path("a.md")),
        theirs.prune(&path("c")),
        theirs.clear(&path("c")),
        theirs.rename(&path("a.md"), &path("e.md"), true),
        theirs.undo(NonZeroUsize::MIN).map(drop),
        theirs.takes().map(drop),
    ];
    for (nth, refused) in refused.into_iter().enumerate() {
        assert!(matches!(*refused.unwrap_err(), Error::Barred { .. }), "{nth}");
    }
    assert_eq!(desk.held(), (2, 3), "and what came halfway takes no room");
    desk.send("d.md", "two").unwrap();
}
