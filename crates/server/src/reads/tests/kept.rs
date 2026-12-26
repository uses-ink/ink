use std::os::unix::fs::PermissionsExt as _;
use std::sync::atomic::{AtomicI64, Ordering};

use camino::Utf8PathBuf;
use jiff::{SignedDuration, Timestamp};
use model::Route;
use proptest::prelude::{any, prop, prop_assert_eq, proptest};
use russh::keys::PrivateKey;
use ssh_key::private::Ed25519Keypair;

use super::{at, lost, page, read, wren};
use crate::keys::Account;
use crate::layout::Layout;
use crate::reads::aged::Uptime;
use crate::reads::{Count, Fetcher, Hit, Named, Reads, Source};
use crate::writers::Writers;

/// A folder of its own for a server, and its layout.
fn place() -> (tempfile::TempDir, Layout) {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
    (temp, layout)
}

fn noon() -> Timestamp {
    "2026-12-26T12:00Z".parse().unwrap()
}

proptest! {
    #[test]
    fn whatever_is_written_down_reads_back_the_same(
        asked in prop::collection::vec((
            "(/(index\\.html|a|%20|\\PC|%[0-9A-F]{2}|[e.\u{301}%]){1,4}){1,3}/?",
            "(www\\.|WWW\\.){0,3}([a-z0-9_-]{1,4}\\.){0,2}(com|test|lan|A1)\\.{0,2}",
            "\\PC{0,9}[A-Za-z0-9._ ]{1,12}[/ ;][ (]?[0-9]{1,8} (subscriber|reader)s?",
            any::<bool>(),
        ), 1..8),
    ) {
        let now = at("2026-12-26T12:00");
        let mut count = Count::default();
        for (path, host, agent, gone) in &asked {
            let source = || Named::read(host).map_or(Source::Unsaid, Source::Host);
            if let Some(route) = Route::asked(path) {
                count.note(now, if *gone { Hit::Lost(route, source()) } else { Hit::Read(route, source()) });
            }
            if let Some((fetcher, many)) = Fetcher::read(agent) {
                count.note(now, Hit::Feed(fetcher, many));
            }
        }
        let written = serde_json::to_vec(&count).unwrap();
        prop_assert_eq!(serde_json::from_slice::<Count>(&written).unwrap(), count);
    }
}

#[test]
fn a_name_that_cannot_be_read_costs_itself_and_two_that_are_one_are_added_up() {
    let now = at("2026-12-26T12:00");
    let mut count = Count::default();
    for host in ["news.test", "bad.test", "twin.test"] {
        count.note(now, read("/", Some(host)));
        count.note(now, read("/", Some(host)));
    }
    let written = serde_json::to_string(&count).unwrap();
    let broken = written.replace("\"bad.test\"", "\"com\"").replace("\"twin.test\"", "\"news.test\"");
    let read: Count = serde_json::from_str(&broken).unwrap();
    let hosts: Vec<_> = read.from.iter().map(|(host, count)| (host.as_str(), count.all)).collect();
    assert_eq!((hosts, read.site.all, read.links.len()), (vec![("news.test", 4)], 6, 1));
}

/// How many days after the first it is, by the clock and by how long the system is on.
static LATER: AtomicI64 = AtomicI64::new(0);
static UP: AtomicI64 = AtomicI64::new(0);

#[test]
fn what_is_over_leaves_the_disk_of_a_site_nobody_reads_too() {
    for closed in [false, true] {
        LATER.store(0, Ordering::Relaxed);
        over(closed);
    }
}

fn over(closed: bool) {
    let (_temp, layout) = place();
    let (writers, random) = (Writers::new(layout.clone()), &mut rand::rng());
    let key = PrivateKey::from(Ed25519Keypair::from_seed(&[1; 32])).public_key().clone();
    writers.join(&Account { handle: wren(), key }, &writers.invite(None, random).unwrap(), 0, random).unwrap();
    let later = || noon() + SignedDuration::from_hours(24 * LATER.load(Ordering::Relaxed));
    let reads =
        Reads::on(layout.clone(), later, || Uptime { boot: None, seconds: 86_400 * UP.load(Ordering::Relaxed) });
    reads.note(&wren(), read("/", Some("rss.jane.test")));
    for page in ["/gone/", "/mended/"] {
        reads.note(&wren(), read(page, None));
    }
    reads.note(&wren(), lost("/gone/", Some("rss.jane.test")));
    reads.note(&wren(), lost("/mended/", Some("rss.jane.test")));
    reads.settle(|_, route| route.as_str() == "/mended/");
    let kept = || std::fs::read_to_string(layout.reads(&wren())).unwrap();
    let lost = || reads.of(&wren()).unwrap().lost.iter().map(|((page, _), _)| page.clone()).collect::<Vec<_>>();
    assert_eq!(lost(), [Some(page("/gone/"))]);
    if closed {
        writers.close(&wren()).unwrap();
        reads.note(&wren(), read("/", None));
    }
    // So many days, of which the server sees the last begin.
    let pass = |days: i64| {
        LATER.fetch_add(days - 1, Ordering::Relaxed);
        reads.settle(|_, _| false);
        LATER.fetch_add(1, Ordering::Relaxed);
        UP.fetch_add(1, Ordering::Relaxed);
        reads.settle(|_, _| false);
    };
    pass(9);
    let count = reads.of(&wren()).unwrap();
    assert_eq!((count.hours.iter().count(), count.site.days.iter().count()), (0, 1));
    pass(191);
    let count = reads.of(&wren()).unwrap();
    assert!(!kept().contains("jane") && lost().is_empty(), "{}", kept());
    assert_eq!((count.site.all, count.other.all, count.missed.all), (3, 1, 1), "it still counts");
}

#[test]
fn a_read_counts_once_however_the_disk_fails_and_is_told_meanwhile() {
    let (_temp, layout) = place();
    let reads = Reads::new(layout.clone(), noon);
    let settle = || reads.settle(|_, _| false);
    let all = || reads.of(&wren()).unwrap().site.all;
    reads.note(&wren(), read("/", None));
    settle();
    let folder = layout.reads(&wren()).parent().unwrap().to_owned();
    let mode = |mode| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).unwrap();
    // It is renamed, but the folder cannot be opened to make that last.
    mode(0o300);
    reads.note(&wren(), read("/", None));
    (0..3).for_each(|_| settle());
    mode(0o700);
    assert_eq!(all(), 2);
    // Nothing can be written at all.
    mode(0o500);
    reads.note(&wren(), read("/", None));
    settle();
    assert_eq!(all(), 3);
    mode(0o700);
    settle();
    assert_eq!((all(), Reads::new(layout, noon).of(&wren()).unwrap().site.all), (3, 3));
}

#[test]
fn a_file_that_holds_no_numbers_is_kept_and_counting_begins_anew() {
    let (_temp, layout) = place();
    let reads = Reads::new(layout.clone(), noon);
    reads.note(&wren(), read("/", None));
    reads.settle(|_, _| false);
    std::fs::write(layout.reads(&wren()), "\0\0").unwrap();
    reads.note(&wren(), read("/", None));
    let told = |count: Count| (count.site.all, count.anew.map(|day| day.0.to_string()));
    let anew = (1, Some("2026-12-26".to_owned()));
    assert_eq!(told(reads.of(&wren()).unwrap()), anew);
    reads.settle(|_, _| false);
    assert_eq!(told(Reads::new(layout.clone(), noon).of(&wren()).unwrap()), anew);
    assert_eq!(std::fs::read(layout.unread(&wren())).unwrap(), b"\0\0");
    assert_eq!(layout.others(&wren()).unwrap(), Vec::<Utf8PathBuf>::new());
    // One that may not be read is left as it is.
    let mode = |mode| std::fs::set_permissions(layout.reads(&wren()), std::fs::Permissions::from_mode(mode)).unwrap();
    mode(0o000);
    assert!(reads.of(&wren()).is_err());
    mode(0o600);
    assert_eq!(told(reads.of(&wren()).unwrap()), anew);
}
