use std::sync::atomic::{AtomicI64, Ordering};

use camino::Utf8PathBuf;
use jiff::{SignedDuration, Timestamp};
use model::Handle;

use super::{Count, Reads};
use crate::layout::Layout;

/// How many days after the first of December it is.
static DAY: AtomicI64 = AtomicI64::new(0);

fn clock() -> Timestamp {
    let first: Timestamp = "2026-12-01T12:00Z".parse().unwrap();
    first + SignedDuration::from_hours(24 * DAY.load(Ordering::Relaxed))
}

fn wren() -> Handle {
    "wren".parse().unwrap()
}

#[test]
fn what_is_read_is_counted_by_page_day_and_where_it_was_linked() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
    let reads = || Reads::new(layout.clone(), clock);
    let (first, home) = (reads(), "/".parse().unwrap());
    assert_eq!(first.of(&wren()).unwrap(), Count::default());
    first.note(&wren(), &home, Some("news.test".to_owned()));
    first.settle();
    first.note(&wren(), &"/a/".parse().unwrap(), None);
    first.note(&wren(), &home, None);
    assert_eq!(first.of(&wren()).unwrap().all(), 3, "what is not written down yet counts");
    DAY.store(40, Ordering::Relaxed);
    let later = reads();
    later.note(&wren(), &home, None);
    let (count, today) = (later.of(&wren()).unwrap(), later.today());
    assert_eq!((count.all(), count.since), (4, "2026-12-01".parse().ok()), "another server goes on with it");
    assert_eq!(count.days(today), [vec![0; Count::DAYS - 1], vec![1]].concat());
    assert_eq!(Count::top(&count.pages, today), [(&home, 1)]);
    assert!(Count::top(&count.from, today).is_empty() && count.from.contains_key("news.test"));
}

#[test]
fn hosts_that_readers_make_up_take_only_so_much_room() {
    let (mut kept, today, home) = (Count::default(), "2026-12-01".parse().unwrap(), "/".parse().unwrap());
    for _ in 0..3 {
        kept.note(today, &home, Some("real.test".to_owned()));
    }
    for round in 0..3 {
        let mut new = Count::default();
        (0..9_999).for_each(|n| new.note(today, &home, Some(format!("{round}.{n}.test"))));
        assert_eq!(new.from.len(), Count::HOSTS);
        kept.add(&new, today);
    }
    assert_eq!((kept.from.len(), kept.all()), (Count::HOSTS, 3 + 3 * 9_999));
    assert_eq!(Count::top(&kept.from, today)[0], (&"real.test".to_owned(), 3));
}
