use std::net::IpAddr;
use std::num::NonZeroU32;

use tokio_util::sync::CancellationToken;

use super::{Crowd, Place, Seat, Taken};

fn at(from: &str) -> Place {
    from.parse::<IpAddr>().unwrap().into()
}

#[test]
fn no_place_takes_every_seat() {
    let crowd = Crowd::new(3, 2, NonZeroU32::new(9).unwrap());
    let seat = |from: &str| crowd.seat(at(from), CancellationToken::new());
    let home = [seat("2001:db8::1"), seat("2001:db8::2")];
    assert!(home.iter().all(Result::is_ok));
    assert_eq!(seat("2001:db8::3").unwrap_err(), Taken::Theirs, "the same /64");
    let other = seat("::ffff:192.0.2.1");
    assert!(other.is_ok());
    drop(home);
    let more = seat("192.0.2.1");
    assert!(more.is_ok() && seat("192.0.2.1").is_err(), "one address, written in two ways");
    drop((other, more));
    assert!(crowd.here().open.is_empty());
}

#[test]
fn whoever_comes_too_often_is_turned_away_alone() {
    let crowd = Crowd::new(9, 9, NonZeroU32::new(2).unwrap());
    let seat = |from: &str| crowd.seat(at(from), CancellationToken::new()).is_ok();
    assert_eq!([(); 3].map(|()| seat("192.0.2.1")), [true, true, false]);
    assert!(seat("192.0.2.2"));
}

#[test]
fn a_line_with_many_networks_makes_room_and_who_is_known_stays() {
    let crowd = Crowd::new(4, 2, NonZeroU32::new(9).unwrap());
    let ends = [(); 5].map(|()| CancellationToken::new());
    let mut froms = ["2001:db8:0:1::1", "2001:db8:0:1::1", "2001:db8:0:2::1", "2001:db8:0:3::1"].iter().zip(&ends);
    let line: Vec<Seat> = froms.by_ref().map(|(from, end)| crowd.seat(at(from), end.clone()).unwrap()).collect();
    let few = Crowd::new(1, 2, NonZeroU32::new(9).unwrap());
    let _one = few.seat(at("192.0.2.1"), CancellationToken::new()).unwrap();
    let more = few.seat(at("192.0.2.1"), CancellationToken::new());
    assert_eq!(more.unwrap_err(), Taken::All, "one more from where all are");
    line.first().unwrap().stay();
    let gone = || ends.each_ref().map(CancellationToken::is_cancelled);
    let one = crowd.seat(at("192.0.2.1"), ends.last().unwrap().clone()).unwrap();
    assert_eq!(gone(), [false, false, true, false, false], "one where it is most crowded");
    one.stay();
    let two = crowd.seat(at("198.51.100.1"), CancellationToken::new()).unwrap();
    assert_eq!(gone(), [false, true, true, false, false], "one of the line again, but not who is known");
    line.iter().for_each(Seat::stay);
    two.stay();
    assert!(crowd.seat(at("203.0.113.1"), CancellationToken::new()).is_err(), "all are known");
}

#[test]
fn the_writer_with_most_gives_one_up_and_strangers_leave_writers_as_many_as_they_have() {
    let crowd = Crowd::new(6, 6, NonZeroU32::new(99).unwrap());
    let ends = [(); 6].map(|()| CancellationToken::new());
    let seats = ends.each_ref().map(|end| crowd.seat(at("192.0.2.1"), end.clone()).unwrap());
    for (seat, who) in seats.iter().zip(["wren", "wren", "wren", "wren", "robin", "robin"]) {
        seat.seats(&who.parse().unwrap());
    }
    let gone = || ends.each_ref().map(CancellationToken::is_cancelled);
    // From a network each, and never known.
    let mut comes = (1..9).map(|n| crowd.seat(at(&format!("198.51.{n}.1")), CancellationToken::new()));
    let _one = comes.next().unwrap().unwrap();
    assert_eq!(gone(), [false, false, false, true, false, false], "the newest of who has most");
    let strangers: Vec<_> = comes.filter_map(Result::ok).collect();
    assert_eq!(gone().iter().filter(|gone| **gone).count(), 2, "{strangers:?}");
}

#[test]
fn a_seat_that_was_left_goes_to_the_next() {
    let crowd = Crowd::new(1, 1, NonZeroU32::new(9).unwrap());
    let one = crowd.seat(at("192.0.2.1"), CancellationToken::new()).unwrap();
    one.leave();
    let two = crowd.seat(at("192.0.2.1"), CancellationToken::new());
    assert!(two.is_ok());
    drop(one);
    assert_eq!(crowd.here().open.len(), 1);
}
