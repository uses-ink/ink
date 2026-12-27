//! Pictures are shrunk after the site is live.

use std::io::Cursor;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use jiff::Timestamp;

use crate::soon::soon;
use crate::town::{Done, Town};

/// A picture this wide, and low: whoever shrinks it gives way to all else on the machine. From 700 it has a smaller copy.
fn picture(width: u32) -> Vec<u8> {
    let image = image::RgbImage::from_fn(width, 20, |x, _| image::Rgb([u8::try_from(x % 256).unwrap(), 90, 40]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

/// Sends a post with a picture, and then that.
fn sent(town: &Town) -> Done {
    assert!(town.ssh("wren", &["hi.md"], b"![a canal](canal.png)\n").ok());
    town.ssh("wren", &["canal.png"], &picture(700))
}

#[test]
fn a_site_is_live_before_its_pictures_are_shrunk() {
    let town = Town::new();
    let sent = sent(&town);
    assert!(sent.ok(), "{}", sent.err);
    let (live, rest) = sent.err.split_once("1 picture is still being made smaller").unwrap();
    assert!(live.contains("wren.") && rest.contains("your pictures are smaller now"), "{}", sent.err);
    assert!(town.page("wren", "/hi/").contains("image/avif") && town.has("wren", "/canal.png-640w.avif"));
    // Nothing is left to do, so nothing more is said, and none is due.
    let again = town.ssh("wren", &["hi.md"], b"![a boat](canal.png)\n");
    assert!(again.ok() && !again.err.contains("picture"), "{}", again.err);
    assert!(town.page("wren", "/hi/").contains("image/avif"));
    assert!(!town.ssh("wren", &["status"], b"").out.contains("not on the site"));
}

/// The feed of a site, as text.
fn feed(town: &Town) -> String {
    town.page("wren", "/feed.xml")
}

#[test]
fn the_jpeg_of_the_feed_is_made_after_the_site_is_live() {
    let town = Town::new();
    // On a page that is no post, a picture that is not the one beside a link to it gets its smaller copies and no JPEG.
    assert!(town.ssh("wren", &["dot.png"], &picture(20)).ok());
    assert!(town.ssh("wren", &["about.md"], b"![a dot](dot.png)\n\n![a canal](canal.png)\n").ok());
    let wide = town.ssh("wren", &["canal.png"], &picture(1500));
    assert!(wide.ok() && town.has("wren", "/canal.png-640w.avif"), "{}", wide.err);
    assert!(!town.has("wren", "/canal.png-1280w.jpg"));
    // A post shows it in the feed. Only the JPEG is left to make, and nothing gets smaller to be told of.
    let posted = town.ssh("wren", &["2026-01-01-ride.md"], b"![a canal](canal.png)\n");
    assert!(posted.ok() && !posted.err.contains("smaller"), "{}", posted.err);
    soon("it did not come", || town.has("wren", "/canal.png-1280w.jpg"));
    soon("the feed does not show it", || feed(&town).contains("canal.png-1280w.jpg"));
    // One that comes to a post's picture gets both at once.
    assert!(town.ssh("wren", &["2026-01-02-boat.md"], b"![a boat](boat.png)\n").ok());
    assert!(town.ssh("wren", &["boat.png"], &picture(1400)).ok());
    assert!(town.has("wren", "/boat.png-640w.avif") && town.has("wren", "/boat.png-1280w.jpg"));
    assert!(feed(&town).contains("boat.png-1280w.jpg"), "{}", feed(&town));
}

#[test]
fn a_post_that_came_by_itself_with_a_picture_is_told_of() {
    /// Whether it is Christmas by the clock below.
    static DAY: AtomicBool = AtomicBool::new(false);
    fn eve() -> Timestamp {
        let now = if DAY.load(Ordering::Relaxed) { "2026-12-25T00:00:00Z" } else { "2026-12-24T23:59:59Z" };
        now.parse().unwrap()
    }
    let town = Town::with(|host| host.worker.clock = eve);
    assert!(town.ssh("wren", &["canal.png"], &picture(700)).ok());
    assert!(town.ssh("wren", &["2026-12-25-day.md"], b"![a canal](canal.png)\n").ok());
    DAY.store(true, Ordering::Relaxed);
    soon("it did not come", || town.has("wren", "/day/"));
    // Made by the build that follows the one for the day, which nobody heard either.
    soon("no smaller copy", || town.has("wren", "/canal.png-640w.avif"));
    let said = town.ssh("wren", &["2027-02-01-plan.md"], b"# Plan\n");
    assert!(said.ok() && said.err.contains("2026-12-25-day.md"), "{}", said.err);
}

/// Puts a script in the place of `ink` that does `what` instead of shrinking a picture. The line it read goes on through a
/// fifo it holds open itself, for `ink` ends once its stdin does.
fn broken(what: &str) -> (Town, tempfile::TempDir) {
    let temp = tempfile::tempdir().unwrap();
    let script = temp.path().join("ink");
    let town = Town::with(|host| {
        let ink = &host.worker.program;
        let text = format!(
            "#!/bin/sh\n[ \"$1\" = shrink ] || exec '{ink}' \"$@\"\nread -r line\ncase \"$line\" in '{{\"make\"'*) {what} ;; esac\n\
             mkfifo \"$0.$$\"\nexec 3<>\"$0.$$\"\necho \"$line\" >&3\nexec '{ink}' \"$@\" <&3\n"
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
    });
    (town, temp)
}

#[test]
fn a_picture_that_breaks_whoever_reads_it_is_left_out_and_the_site_stays() {
    let (town, _script) = broken("ulimit -c 0; kill -ABRT $$");
    let sent = sent(&town);
    assert!(sent.ok() && sent.err.contains("reading it takes more than it may"), "{}", sent.err);
    assert!(!town.has("wren", "/canal.png") && town.has("wren", "/hi/"));
}

#[test]
fn one_that_was_only_stopped_is_served_as_it_was_sent() {
    let (town, _script) = broken("kill -KILL $$");
    let sent = sent(&town);
    assert!(sent.ok() && sent.err.contains("stay as large as you sent them"), "{}", sent.err);
    assert!(town.has("wren", "/canal.png") && !town.page("wren", "/hi/").contains("image/avif"));
}

#[test]
fn a_build_that_has_too_little_memory_is_given_all_there_may_be() {
    let temp = tempfile::tempdir().unwrap();
    let (script, said) = (temp.path().join("ink"), temp.path().join("said"));
    let town = Town::with(|host| {
        // Whatever it is lent first is too little.
        let (ink, to) = (&host.worker.program, said.display());
        let text = format!(
            "#!/bin/sh\nfor word; do [ \"$was\" = --memory ] && had=${{word%B}}; was=$word; done\necho \"$had\" >> '{to}'\n\
             [ \"$had\" -lt {} ] && ulimit -c 0 && kill -ABRT $$\nexec '{ink}' \"$@\"\n",
            host.worker.memory
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
    });
    let sent = town.ssh("wren", &["hi.md"], b"Hi.\n");
    assert!(sent.ok(), "{}", sent.err);
    let lent: Vec<u64> = std::fs::read_to_string(&said).unwrap().lines().map(|line| line.parse().unwrap()).collect();
    assert!(matches!(lent[..], [first, all] if first < all && all == 1 << 30), "{lent:?}");
}

#[test]
fn a_post_has_a_card_soon_and_its_writer_hears_nothing_of_it() {
    let town = Town::with(|host| host.worker.cards = true);
    let sent = town.ssh("wren", &["hi.md"], b"# Hello\n");
    assert!(sent.ok() && !sent.err.contains("picture"), "{}", sent.err);
    // Whoever sends a picture that a page shows waits for all that is made after the site is live.
    assert!(town.ssh("wren", &["shown.md"], b"![a canal](canal.png)\n").ok());
    assert!(town.ssh("wren", &["canal.png"], &picture(700)).ok());
    assert!(town.page("wren", "/hi/").contains("/ink/card."), "{}", town.page("wren", "/hi/"));
}

/// Threads are counted by the system, for the server and all it starts: a machine with many cores has no room for that
/// many on each of them for every writer.
#[test]
fn pictures_are_shrunk_on_no_more_threads_than_there_are_cores_however_many_wait() {
    let temp = tempfile::tempdir().unwrap();
    let (script, busy, two) = (temp.path().join("ink"), temp.path().join("busy"), temp.path().join("two"));
    let town = Town::with(|host| {
        (host.worker.shrinks, host.worker.pictures) = (std::num::NonZeroUsize::MIN, Duration::from_secs(9));
        let (ink, busy, two) = (&host.worker.program, busy.display(), two.display());
        // Long at it, so that a second one would be seen beside it.
        let text = format!(
            "#!/bin/sh\n[ \"$1\" = shrink ] || exec '{ink}' \"$@\"\nmkdir '{busy}' 2>/dev/null || touch '{two}'\n\
             sleep 0.5\nrmdir '{busy}' 2>/dev/null\nexec '{ink}' \"$@\"\n"
        );
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
        host.worker.program = script.to_str().unwrap().into();
    });
    town.admit("robin", "robin");
    std::thread::scope(|scope| {
        for who in ["wren", "robin"] {
            let town = &town;
            scope.spawn(move || {
                assert!(town.ssh(who, &["hi.md"], b"![a canal](canal.png)\n").ok());
                let sent = town.ssh(who, &["canal.png"], &picture(700));
                assert!(sent.ok() && sent.err.contains("your pictures are smaller now"), "{}", sent.err);
            });
        }
    });
    assert!(!two.exists(), "two were at it at once");
}
