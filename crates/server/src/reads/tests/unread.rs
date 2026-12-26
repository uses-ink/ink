use jiff::civil::Date;

use super::clock::Host;
use super::wren;
use crate::kept::Kept;
use crate::reads::{Count, Day};

/// How many hours a day has.
const DAY: i64 = 24;

#[test]
fn numbers_nobody_can_read_are_there_for_a_week_and_go_when_hours_do() {
    let host = Host::new();
    let aside = host.layout.unread(&wren());
    std::fs::write(host.layout.reads(&wren()), "no numbers").unwrap();
    host.reads.of(&wren()).unwrap();
    host.runs(7 * DAY);
    assert_eq!(std::fs::read(&aside).unwrap(), b"no numbers");
    host.runs(DAY);
    assert!(!aside.exists());
    assert_eq!(host.count().anew, Some(Day(Date::constant(2026, 12, 26))), "their writer still hears of it");
}

#[test]
fn numbers_put_aside_on_no_day_or_one_that_is_yet_to_come_go_as_if_it_were_today() {
    for anew in [None, Some(Day(Date::constant(2028, 1, 1)))] {
        let host = Host::new();
        let aside = host.layout.unread(&wren());
        std::fs::write(&aside, "no numbers").unwrap();
        Kept::at(host.layout.reads(&wren())).replace(&Count { anew, ..Count::default() }).unwrap();
        host.runs(DAY);
        assert_eq!((aside.exists(), host.count().anew), (true, Some(Day(Date::constant(2026, 12, 27)))));
        host.runs(8 * DAY);
        assert!(!aside.exists(), "{anew:?}");
    }
}
