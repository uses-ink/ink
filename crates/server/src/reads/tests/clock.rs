use std::cell::Cell;

use camino::Utf8PathBuf;
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp, ToSpan as _};

use super::{at, read, wren};
use crate::kept::Kept;
use crate::layout::Layout;
use crate::reads::few::Weigh as _;
use crate::reads::{Aged, Count, Day, Reads, Uptime};

thread_local! {
    /// How many hours the clock is after noon of the first day, how many the system is on, and how often it was started.
    static NOW: Cell<(i64, i64, u32)> = const { Cell::new((0, 0, 0)) };
}

const YEAR: i64 = 365 * 24;

fn clock() -> Timestamp {
    "2026-12-26T12:00Z".parse::<Timestamp>().unwrap() + SignedDuration::from_hours(NOW.get().0)
}

fn up() -> Uptime {
    let (_, hours, boot) = NOW.get();
    Uptime { boot: serde_json::from_str(&format!("\"{boot}\"")).unwrap(), seconds: hours * 3600 }
}

/// The clock is set so many hours on, or back.
fn leap(hours: i64) {
    let (now, up, boot) = NOW.get();
    NOW.set((now + hours, up, boot));
}

/// A server with one site that was read once on each of 180 days, the last of them today, when they aged.
pub(super) struct Host {
    _temp: tempfile::TempDir,
    pub(super) layout: Layout,
    pub(super) reads: Reads,
}

impl Host {
    pub(super) fn new() -> Self {
        NOW.set((0, 0, 0));
        let temp = tempfile::tempdir().unwrap();
        let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap());
        let now = at("2026-12-26T12:00");
        let mut count = Count::default();
        (0..180).rev().for_each(|ago| count.note(now.checked_sub(ago.days()).unwrap(), read("/", Some("news.test"))));
        Kept::at(layout.reads(&wren())).replace(&count).unwrap();
        Kept::at(layout.aged()).replace(&Aged { day: Some(Day(now.date())), leap: None }).unwrap();
        let host = Self { reads: Reads::on(layout.clone(), clock, up), layout, _temp: temp };
        host.settle();
        host
    }

    fn settle(&self) {
        self.reads.settle(|_, _| false);
    }

    /// So many hours pass, and at the end of each it settles.
    pub(super) fn runs(&self, hours: i64) {
        for _ in 0..hours {
            let (now, up, boot) = NOW.get();
            NOW.set((now + 1, up + 1, boot));
            self.settle();
        }
    }

    fn restart(&mut self) {
        self.reads = Reads::on(self.layout.clone(), clock, up);
        self.settle();
    }

    /// The machine is off for so many hours, and started again.
    fn off(&mut self, hours: i64) {
        let (now, _, boot) = NOW.get();
        NOW.set((now + hours, 0, boot + 1));
        self.restart();
    }

    pub(super) fn count(&self) -> Count {
        Kept::at(self.layout.reads(&wren())).read().unwrap().unwrap()
    }

    /// How many days are told apart still, how many hosts are named, and how often it was read in all.
    fn left(&self) -> (usize, usize, u64) {
        let count = self.count();
        (count.site.days.iter().count(), count.from.len(), count.site.all)
    }
}

#[test]
fn a_day_goes_when_the_next_begins_and_a_round_more_takes_nothing() {
    let mut host = Host::new();
    let before = host.left();
    host.settle();
    host.restart();
    assert_eq!((before, host.left()), ((180, 1, 180), (180, 1, 180)));
    host.runs(3 * 24);
    assert_eq!(host.left(), (177, 1, 180));
}

#[test]
fn a_server_that_is_started_every_hour_lets_go_all_the_same() {
    let mut host = Host::new();
    for _ in 0..3 * 24 {
        host.runs(1);
        host.restart();
    }
    assert_eq!(host.left(), (177, 1, 180));
    leap(200 * 24);
    for _ in 0..25 {
        host.restart();
        host.runs(1);
    }
    assert_eq!(host.left(), (0, 0, 180), "how long it was there is known over a start");
}

/// What a clock does to those days: how many hours it is off, how long, and how many of the days are left then, when it is
/// right again, and two days later.
fn off(by: i64, hours: i64) -> [usize; 3] {
    let host = Host::new();
    leap(by);
    host.settle();
    host.runs(hours);
    let wrong = host.left().0;
    leap(-by);
    host.settle();
    let right = host.left().0;
    host.runs(48);
    assert_eq!(host.left().2, 180, "it still counts");
    [wrong, right, host.left().0]
}

#[test]
fn a_clock_that_is_wrong_for_less_than_a_day_costs_nothing() {
    for by in [YEAR, -20_000 * 24] {
        assert_eq!(off(by, 1), [180, 180, 178], "{by}");
        assert_eq!(off(by, 23), [180, 179, 177], "{by}: midnight was there while it was off");
    }
}

/// After a day nothing tells a clock that is wrong from a server that was off for as long.
#[test]
fn a_clock_that_is_wrong_for_longer_is_believed_and_one_that_is_behind_takes_nothing() {
    assert_eq!(off(YEAR, 25), [0, 0, 0]);
    assert_eq!(off(-20_000 * 24, 25), [180, 180, 177], "three midnights went by");
}

#[test]
fn a_server_that_was_off_for_long_lets_go_a_day_late() {
    let mut host = Host::new();
    leap(200 * 24);
    host.restart();
    host.runs(23);
    assert_eq!(host.left(), (180, 1, 180));
    host.off(0);
    assert_eq!(host.left(), (180, 1, 180), "the machine starts anew, and what it ran before still counts");
    host.runs(1);
    assert_eq!(host.left(), (0, 0, 180));
}

#[test]
fn a_machine_that_is_off_at_night_and_was_off_for_a_day_ages_again() {
    let mut host = Host::new();
    host.off(38);
    for _ in 0..200 {
        host.runs(10);
        host.off(14);
    }
    assert_eq!(host.left(), (0, 0, 180));
}

#[test]
fn a_clock_that_is_far_behind_dates_nothing_though_it_is_not_known_when_numbers_aged() {
    let mut host = Host::new();
    std::fs::remove_file(host.layout.aged()).unwrap();
    leap(-20_000 * 24);
    host.restart();
    host.reads.note(&wren(), read("/", None));
    host.runs(1);
    let site = host.count().site;
    assert_eq!((site.all, site.since.unwrap() > Day(Date::constant(2026, 1, 1))), (181, true));
}

#[test]
fn a_read_is_never_dated_before_the_last_round() {
    let host = Host::new();
    leap(-20_000 * 24);
    host.settle();
    host.reads.note(&wren(), read("/", None));
    host.runs(1);
    let site = host.count().site;
    assert_eq!((site.all, site.days.iter().count(), site.last(Day(Date::MAX)).map(|day| day.0.to_string())), {
        (181, 180, Some("2026-12-26".to_owned()))
    });
    leap(20_000 * 24 + 48);
    host.reads.note(&wren(), read("/", None));
    assert_eq!(
        host.reads.of(&wren()).unwrap().site.last(Day(Date::MAX)).unwrap().0.to_string(),
        "2026-12-28",
        "the clock's day"
    );
}
