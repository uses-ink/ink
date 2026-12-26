//! Two locks, taken in one order: a writer's folder before the domains.

use std::fs::File;
use std::time::Duration;

use model::Front;

use super::{BLOG, Host, clock, handle};
use crate::front::{Fronts, State};

#[tokio::test(flavor = "multi_thread")]
async fn a_name_the_host_takes_while_a_look_writes_does_not_come_back() {
    for block in [false, true] {
        let host = Host::new();
        host.zone.point(BLOG, "wren.uses.ink");
        host.add("wren", BLOG);
        host.look("wren").await;
        let (wren, name): (_, Front) = (handle("wren"), BLOG.parse().unwrap());
        let fronts = &host.proof.fronts;
        // A command of the host is a process of its own: only the lock on the file is between it and a look.
        let command = Fronts::new(host.layout.clone());
        let look = fronts.change().unwrap();
        let read = fronts.book(&wren).unwrap();
        std::thread::scope(|scope| {
            let taken = scope
                .spawn(|| if block { command.block("example.com", clock()) } else { command.remove(BLOG, clock()) });
            std::thread::sleep(Duration::from_millis(100));
            // What the look read before the host asked, written after.
            fronts.hold(&name, &wren).unwrap();
            fronts.keep(&wren, &read).unwrap();
            drop(look);
            assert_eq!(taken.join().unwrap().unwrap(), std::slice::from_ref(&wren));
        });
        assert_eq!((host.served("wren"), fronts.holder(&name).unwrap()), (None, None), "blocked: {block}");
        assert_eq!(fronts.book(&wren).unwrap().tie.unwrap().state, State::Taken, "blocked: {block}");
    }
}

/// Whoever deletes a writer holds their folder and waits for the domains. So nothing that holds the domains may wait
/// for a folder, or the two would wait for each other until one gives up.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_that_changes_domains_asks_for_a_writers_folder() {
    let host = Host::new();
    host.zone.point(BLOG, "wren.uses.ink");
    host.add("wren", BLOG);
    let fronts = &host.proof.fronts;
    let folder = File::open(host.layout.writer(&handle("wren"))).unwrap();
    folder.lock().unwrap();
    assert_eq!(host.look("wren").await.0, Some(State::Live));
    host.add("wren", "other.example.com");
    assert!(fronts.free().unwrap().bad.is_empty());
    fronts.rest(|_| true, true, clock()).unwrap();
    assert_eq!(fronts.remove(BLOG, clock()).unwrap().len(), 1);
    assert_eq!(fronts.block("example.com", clock()).unwrap().len(), 1);
    fronts.release(&handle("wren")).unwrap();
}
