mod clock;
mod few;
mod kept;
mod unread;

use std::sync::atomic::{AtomicI64, Ordering};

use camino::Utf8PathBuf;
use jiff::civil::DateTime;
use jiff::{SignedDuration, Timestamp, ToSpan as _};
use model::Handle;

use super::page::Page;
use super::{Count, Hit, Named, Over, Pace, Reads, Source, Span};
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

fn page(route: &str) -> Page {
    Page(route.parse().unwrap())
}

fn from(host: Option<&str>) -> Source<Named<'_>> {
    host.map_or(Source::Unsaid, |host| Source::Host(Named::read(host).unwrap()))
}

fn read<'r>(route: &str, host: Option<&'r str>) -> Hit<'r> {
    Hit::Read(route.parse().unwrap(), from(host))
}

fn lost<'r>(route: &str, host: Option<&'r str>) -> Hit<'r> {
    Hit::Lost(route.parse().unwrap(), from(host))
}

fn at(text: &str) -> DateTime {
    text.parse().unwrap()
}

fn span(text: &str) -> Span {
    text.parse().unwrap()
}

#[test]
fn what_is_read_is_counted_by_page_day_and_where_it_was_linked() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
    let reads = || Reads::new(layout.clone(), clock);
    let first = reads();
    assert_eq!(first.of(&wren()).unwrap(), Count::default());
    first.note(&wren(), read("/", Some("lobste.rs")));
    first.settle(|_, _| false);
    first.note(&wren(), read("/a/", None));
    first.note(&wren(), read("/", None));
    assert_eq!(first.of(&wren()).unwrap().site.all, 3, "what is not written down yet counts");
    first.settle(|_, _| false);
    DAY.store(40, Ordering::Relaxed);
    let later = reads();
    later.note(&wren(), read("/", None));
    let (count, now) = (later.of(&wren()).unwrap(), later.now());
    let over = Over { count: &count, span: Span::default(), now };
    assert_eq!(count.site.since.map(|day| day.0.to_string()).as_deref(), Some("2026-12-01"));
    assert_eq!((count.site.all, over.all().now), (4, 1), "another server goes on with it");
    assert_eq!(over.bars().counts(), [vec![0; 29], vec![1]].concat());
    assert_eq!(over.pages().iter().map(|(page, often)| (page.0.as_str(), often.now)).collect::<Vec<_>>(), [("/", 1)]);
    assert_eq!((count.from.len(), over.hosts().len()), (1, 0), "it came once");
    assert_eq!(over.bars().pace, Pace::Day);
}

/// Two reads a day for so many days up to this moment, each at noon.
fn steady(days: i64, now: DateTime) -> Count {
    let mut count = Count::default();
    for ago in (0..days).rev() {
        let mut later = Count::default();
        let day = now.checked_sub(ago.days()).unwrap().date();
        later.note(day.at(1, 0, 0, 0), read("/", Some("news.test")));
        later.note(day.at(11, 0, 0, 0), read("/a/", None));
        count.add(&later, day.at(12, 0, 0, 0));
        count.age(day.at(12, 0, 0, 0));
    }
    count
}

#[test]
fn a_time_is_set_beside_as_much_before_it_only_when_all_of_that_was_counted() {
    let now = at("2026-12-26T12:00");
    let count = steady(400, now);
    let often = |typed: &str| {
        let often = Over { count: &count, span: span(typed), now }.all();
        (often.now, often.before)
    };
    assert_eq!((often("1"), often("7d"), often("30"), often("90")), {
        ((2, Some(2)), (14, Some(14)), (60, Some(60)), (180, Some(180)))
    });
    assert_eq!(often("91d"), (182, None), "the days before are added up by now");
    assert_eq!(often("5m"), (296, Some(296)), "the month it ends in is cut at the same day");
    assert_eq!((often("12m").0, often("12m").1), (2 * 360, None), "it is only 400 days old");
    assert_eq!(often("all"), (800, None));
    let early = Over { count: &count, span: span("1d"), now: at("2026-12-26T09:00") };
    assert_eq!(early.all().before, Some(1), "yesterday is cut at the same hour");
}

#[test]
fn bars_are_as_short_as_time_is_still_told_apart() {
    let now = at("2026-12-26T12:00");
    let count = steady(400, now);
    let bars = |typed: &str| Over { count: &count, span: span(typed), now }.bars();
    let sum = |typed: &str| bars(typed).counts().iter().sum::<u64>();
    assert_eq!((bars("1d").pace, bars("1d").each.len(), sum("1d")), (Pace::Hour, 13, 2));
    assert_eq!((bars("90d").pace, bars("90d").each.len(), sum("90d")), (Pace::Day, 90, 180));
    assert_eq!((bars("5m").pace, bars("12m").pace, bars("12m").each.len()), (Pace::Day, Pace::Month, 12));
    assert_eq!((bars("all").pace, sum("all")), (Pace::Month, 800), "nothing is lost when days are added up");
    assert!(count.site.days.iter().count() == 180 && count.hours.iter().count() == 2 * 8);
}

#[test]
fn a_page_knows_its_own_life_and_who_led_to_it() {
    let now = at("2026-12-26T12:00");
    let mut count = steady(3, now);
    let mut spike = Count::default();
    (0..9).for_each(|_| spike.note(now, read("/a/", Some("hn.test"))));
    spike.note(now, Hit::Read("/a/".parse().unwrap(), Source::Own));
    count.add(&spike, now);
    let over = Over { count: &count, span: Span::All, now };
    let series = count.pages.get(&page("/a/")).unwrap();
    assert_eq!((series.all, series.best.map(|(day, most)| (day.0.to_string(), most))), {
        (13, Some(("2026-12-26".to_owned(), 11)))
    });
    let links: Vec<_> = over.links(&page("/a/")).into_iter().map(|(host, reads)| (host.as_str(), reads)).collect();
    assert_eq!(links, [("hn.test", 9)]);
    let rest = over.rest().map(|(_, often)| often.now);
    assert_eq!(rest, [1, 3, 0], "one from the site itself, three did not say");
}

#[test]
fn a_feed_is_followed_by_as_many_as_its_services_last_said() {
    let now = at("2026-12-26T12:00");
    let mut count = Count::default();
    for (ago, name, many) in [(100, "Old", 40), (40, "Feedly", 7), (2, "Feedly", 9), (0, "Feedbin", 3)] {
        let (then, mut later) = (now.checked_sub(i64::from(ago).days()).unwrap(), Count::default());
        later.note(then, Hit::Feed(name.parse().unwrap(), many));
        count.add(&later, then);
        count.age(then);
    }
    let over = Over { count: &count, span: Span::default(), now };
    let feeds: Vec<_> = over.feeds().into_iter().map(|(fetcher, many)| (fetcher.to_string(), many)).collect();
    assert_eq!(feeds, [("Feedly".to_owned(), 9), ("Feedbin".to_owned(), 3)], "one that stopped asking is out");
    assert_eq!(over.followed().counts().last(), Some(&12));
}

#[test]
fn an_address_is_told_only_when_the_site_once_had_it_and_any_other_by_who_links_there() {
    let now = at("2026-12-26T12:00");
    let mut count = Count::default();
    count.note(now, read("/hello/", None));
    let own = Hit::Lost("/helo/".parse().unwrap(), Source::Own);
    let secret = "/invite/oddly-calmly-tidy-otter";
    let hits =
        [("/hello/", Some("blog.test")), ("/hello/", None), (secret, Some("blog.test")), (secret, Some("blog.test"))];
    let mut new = Count::default();
    hits.into_iter()
        .map(|(route, host)| lost(route, host))
        .chain([own, lost("/typo/", Some("once.test"))])
        .for_each(|hit| new.note(now, hit));
    count.take(new, now);
    let over = Over { count: &count, span: Span::default(), now };
    let told: Vec<_> = over
        .lost()
        .into_iter()
        .map(|astray| {
            let from =
                astray.from.iter().map(|(source, many)| (source.map(|host| host.map(ToString::to_string)), *many));
            (astray.page.map(|page| page.0.to_string()), from.collect::<Vec<_>>())
        })
        .collect();
    let blog = || Source::Host(Some("blog.test".to_owned()));
    assert_eq!(
        told,
        [
            (Some("/hello/".to_owned()), vec![(Source::Unsaid, 1), (blog(), 1)]),
            (None, vec![(blog(), 2), (Source::Own, 1), (Source::Host(None), 1)]),
        ]
    );
    let written = serde_json::to_string(&count).unwrap();
    assert!(!["otter", "typo", "helo/"].iter().any(|no| written.contains(no)), "{written}");
}
