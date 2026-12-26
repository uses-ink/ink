use std::net::IpAddr;
use std::sync::atomic::Ordering;

use tokio::time::advance;

use super::{Readers, Seat};
use crate::crowd::Place;

fn at(from: &str) -> Place {
    from.parse::<IpAddr>().unwrap().into()
}

fn gone(seat: &Seat) -> bool {
    seat.reader.gone.load(Ordering::Relaxed)
}

#[tokio::test(start_paused = true)]
async fn one_address_shares_what_it_has_and_only_who_took_nothing_for_a_while_goes() {
    let readers = Readers::new(2);
    let school = at("192.0.2.1");
    let [still, reads] = [(); 2].map(|()| readers.seat());
    let _answers = [&still, &reads].map(|seat| seat.ask(school).unwrap());
    let comes = readers.seat();
    advance(Readers::AGAIN / 2).await;
    reads.moved();
    assert!(comes.ask(school).is_none(), "both took something just now");
    advance(Readers::AGAIN / 2).await;
    assert!(comes.ask(school).is_some());
    assert_eq!([gone(&still), gone(&reads)], [true, false]);
    assert_eq!(readers.full().map(|full| (full.all, full.one)), Some((2, 2)));
    assert_eq!(readers.full(), None, "told once");
}

#[tokio::test(start_paused = true)]
async fn a_connection_between_two_answers_is_closed_before_one_with_an_answer() {
    let readers = Readers::new(1);
    let answered = readers.seat();
    let answer = answered.ask(at("192.0.2.1")).unwrap();
    advance(Readers::AGAIN * 9).await;
    let idle = readers.seat();
    let _new = readers.seat();
    assert_eq!([gone(&answered), gone(&idle)], [false, true]);
    drop(answer);
    answered.sent();
    let _newer = readers.seat();
    assert!(gone(&answered), "all of its answer was sent");
}

#[test]
fn nothing_is_left_of_who_went() {
    let readers = Readers::new(9);
    let seats = [(); 2].map(|()| readers.seat());
    let _answer = seats[0].ask(at("192.0.2.1"));
    drop(seats);
    let here = readers.here();
    assert!(here.idle.is_empty() && here.answered.is_empty() && here.each.is_empty());
}
