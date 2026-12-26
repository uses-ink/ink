//! What one who has just signed up sees of a visit.

use crate::seat::Seat;
use crate::town::Town;

#[test]
fn one_who_signs_up_looks_around_at_once() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let mut seat = Seat::at(&town, "robin", "xterm-256color", "join@127.0.0.1");
    seat.press(&format!("robin\r{invite}\r")).see("press enter to look around, or q to leave");
    seat.press("\r").see("http://robin.localhost/ is yours");
    seat.press("6").see("each lets one friend in");
    seat.press("\r").see("send this to a friend");
    seat.press("qq").see("bye!");
    assert!(seat.done());
}

#[test]
fn one_who_signed_up_may_leave_with_q_alone() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let mut seat = Seat::at(&town, "robin", "xterm-256color", "join@127.0.0.1");
    seat.press(&format!("robin\r{invite}\r")).see("or q to leave");
    seat.press("xq");
    assert!(seat.done());
    assert!(town.ssh("robin", &["hi.md"], b"Hi.\n").ok());
}
