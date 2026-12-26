use jiff::ToSpan as _;

use super::{at, lost, page, read};
use crate::reads::{Count, Fetcher, Hit, Over, Source, Span};

/// The most a stranger can make of every name they may choose.
#[test]
fn names_that_strangers_make_up_take_only_so_much_room_and_push_out_none_that_is_real() {
    let now = at("2026-12-26T12:00");
    let mut kept = Count::default();
    for _ in 0..3 {
        kept.note(now, read("/", Some("real.test")));
    }
    for ago in 0..3 {
        kept.note(now.checked_sub(i64::from(ago).days()).unwrap(), lost("/real/", Some("real.test")));
    }
    let feedly: Fetcher = "Feedly".parse().unwrap();
    for ago in 1..4 {
        kept.feeds.at(feedly.clone()).unwrap().note(now.checked_sub(ago.days()).unwrap(), 12);
    }
    for round in 0..3 {
        let mut new = Count::default();
        for n in 0..2_500 {
            let long = "x".repeat(60);
            let host = format!("{long}.{long}.{long}.{round}.{n}.test");
            new.note(now, read("/", Some(&host)));
            new.note(now, lost(&format!("/{round}/{n}/{}/", "y".repeat(100)), Some(&host)));
            new.note(now, Hit::Feed(format!("{round}x{n}").parse().unwrap(), u32::MAX));
        }
        assert_eq!((new.from.len(), new.links.len(), new.lost.len(), new.feeds.len()), {
            (Count::HOSTS, Count::LINKS, Count::LOST, Count::FEEDS)
        });
        kept.take(new, now);
    }
    assert_eq!((kept.from.len(), kept.links.len(), kept.lost.len(), kept.feeds.len()), {
        (Count::HOSTS, Count::LINKS, Count::LOST, Count::FEEDS)
    });
    let over = Over { count: &kept, span: Span::default(), now };
    assert_eq!((kept.site.all, over.hosts()[0].0.as_str()), (3 + 3 * 2_500, "real.test"));
    assert_eq!((over.lost()[0].page, Over::sum(&over.lost()[0].from)), (Some(&page("/real/")), 3));
    let all: u64 = over.hosts().iter().map(|(_, often)| often.now).chain(over.rest().map(|(_, often)| often.now)).sum();
    assert_eq!(all, kept.site.all, "what has no name any more is told as that");
    assert!(kept.feeds.get(&feedly).is_some(), "one that came for days stays");
    let size = serde_json::to_vec(&kept).unwrap().len();
    assert!(size < 1 << 20, "{size} bytes of what strangers made up");
}

/// Someone fills all there is room for, with names that weigh more than one honest visit.
#[test]
fn a_real_name_gets_in_after_a_flood_and_on_a_site_that_is_honestly_full() {
    let start = at("2026-12-26T12:00");
    let mut kept = Count::default();
    kept.note(start, read("/real/", None));
    for day in 0..3 {
        let now = start.checked_add(i64::from(day).days()).unwrap();
        let mut flood = Count::default();
        for n in 0..500 {
            flood.note(now, read("/", Some(&format!("0{n}.test"))));
            flood.note(now, lost(&format!("/0{n}/"), Some(&format!("0{n}.test"))));
            flood.note(now, Hit::Feed(format!("0{n}").parse().unwrap(), 1));
        }
        kept.take(flood, now);
    }
    // One visit an hour from the next day on.
    let mut now = start;
    for hour in 60..84 {
        now = start.checked_add(i64::from(hour).hours()).unwrap();
        let mut new = Count::default();
        new.note(now, read("/", Some("real.test")));
        new.note(now, lost("/real/", Some("real.test")));
        new.note(now, Hit::Feed("Feedly".parse().unwrap(), 12));
        kept.take(new, now);
        // Others come only once, and take room each time.
        let mut other = Count::default();
        other.note(now, read("/", Some(&format!("1{hour}.test"))));
        kept.take(other, now);
    }
    let over = Over { count: &kept, span: Span::default(), now };
    assert_eq!(over.hosts()[0].0.as_str(), "real.test");
    assert_eq!((over.hosts()[0].1.now, over.lost()[0].page), (24, Some(&page("/real/"))));
    assert!(over.feeds().iter().any(|(fetcher, _)| fetcher.to_string() == "Feedly"));
    assert_eq!(kept.from.len(), Count::HOSTS);
}

/// Those that were counted while the clock was a year ahead of its time look newer than all that come once it is right.
#[test]
fn names_from_a_clock_that_was_ahead_give_way_to_new_ones() {
    let now = at("2026-12-26T12:00");
    let mut kept = Count::default();
    for n in 0..Count::HOSTS {
        kept.note(at("2027-12-26T12:00"), read("/", Some(&format!("0{n}.test"))));
    }
    // So the clock cannot make the file large either: nothing is written for the days between.
    kept.note(now, read("/", Some("0.test")));
    kept.note(at("9999-12-01T12:00"), read("/", None));
    assert!(
        serde_json::to_vec(&kept.site).unwrap().len() < 400 && serde_json::to_vec(&kept.hours).unwrap().len() < 200
    );
    for n in 0..Count::HOSTS {
        let mut new = Count::default();
        new.note(now, read("/", Some(&format!("{n}.real.test"))));
        kept.take(new, now);
    }
    let real = kept.from.iter().filter(|(host, _)| host.as_str().ends_with(".real.test")).count();
    assert_eq!(real, Count::HOSTS, "those that are new have all the room");
    kept.age(now);
    let mut new = Count::default();
    new.note(now, read("/", Some("last.real.test")));
    kept.take(new, now);
    assert!(kept.from.iter().any(|(host, _)| host.as_str() == "last.real.test"), "and so after the next pass");
}

#[test]
fn a_host_is_named_from_its_second_visit_on() {
    let now = at("2026-12-26T12:00");
    let mut count = Count::default();
    count.note(now, read("/", Some("rss.jane.test")));
    count.note(now, read("/", Some("news.test")));
    count.note(now, read("/", Some("news.test")));
    let hosts = |count: &Count| {
        let over = Over { count, span: Span::default(), now };
        let other = over.rest().iter().find(|(source, _)| *source == Source::Host(())).map(|(_, often)| often.now);
        (over.hosts().iter().map(|(host, _)| host.to_string()).collect::<Vec<_>>(), other)
    };
    assert_eq!(hosts(&count), (vec!["news.test".to_owned()], Some(1)));
    count.note(now, lost("/x/", Some("rss.jane.test")));
    assert_eq!(hosts(&count).1, Some(0));
}
