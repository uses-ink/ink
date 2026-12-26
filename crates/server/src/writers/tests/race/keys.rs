//! Who has a key, when two ask at once.

use disk::Hold;

use super::super::{account, town};
use super::{ROOM, admitted, at_once, overtaken};
use crate::writers::{Gone, Return};

// In rounds, unlike the others: a lock that is let go too early shows only when both really run at once, and by chance. With
// that fault put back one round of the 200 showed it.

#[test]
fn a_key_that_is_refused_takes_no_record_another_key_was_added_to() {
    let wren: model::Handle = "wren".parse().unwrap();
    let open = (0..200)
        .filter(|_| {
            let (_temp, writers) = town();
            writers.admit(&account("mira", 1)).unwrap();
            // The first is refused: that key is mira's.
            at_once(
                || drop(writers.admit(&account("wren", 1))),
                || {
                    (0..50).for_each(|_| {
                        if writers.find(&wren).unwrap().is_some() {
                            drop(writers.admit(&account("wren", 2)));
                        }
                    });
                },
            );
            let key = writers.keys().list().unwrap().there.iter().any(|account| account.handle == wren);
            key && writers.find(&wren).unwrap().is_none()
        })
        .count();
    assert_eq!(open, 0, "of 200, so many have a key and no record, so anyone may take the name");
}

#[test]
fn a_key_that_is_refused_at_sign_up_takes_no_record_another_key_was_added_to() {
    let wren: model::Handle = "wren".parse().unwrap();
    let open = (0..200)
        .filter(|_| {
            let (_temp, writers) = town();
            writers.admit(&account("mira", 1)).unwrap();
            let invite = writers.invite(None, &mut rand::rng()).unwrap();
            // The one who signs up is refused: that key is mira's.
            at_once(
                || drop(writers.join(&account("wren", 1), &invite, 0, &mut rand::rng())),
                || {
                    (0..50).for_each(|_| {
                        if writers.find(&wren).unwrap().is_some() {
                            drop(writers.admit(&account("wren", 2)));
                        }
                    });
                },
            );
            let key = writers.keys().list().unwrap().there.iter().any(|account| account.handle == wren);
            key && writers.find(&wren).unwrap().is_none()
        })
        .count();
    assert_eq!(open, 0, "of 200, so many have a key and no record, so anyone may take the name");
}

/// Two computers of one writer: one removes the other, which wants to leave.
#[test]
fn a_removed_computer_that_leaves_at_the_same_moment_takes_nothing_with_it() {
    let (_temp, writers, wren, turn) = admitted();
    let other = account("wren", 2);
    writers.keys().add(&other).unwrap();
    let quit = || writers.quit(&other).map_err(|error| error.to_string());
    overtaken(turn, quit, |_| writers.keys().remove(&other.key).unwrap()).unwrap_err();
    assert!(!writers.closed(&wren).unwrap(), "a key that was removed closed the writer");
}

#[test]
fn finishing_with_one_who_is_let_in_again_meanwhile_leaves_them_alone() {
    let (_temp, writers, wren, turn) = admitted();
    writers.rewrite(&turn, &wren, |writer| writer.gone = Some(Gone::Left)).unwrap();
    let again = |turn: &Hold| writers.rewrite(turn, &wren, |writer| writer.gone = None).unwrap();
    overtaken(turn, || writers.finish(&wren).unwrap(), again);
    assert!(writers.stands(&account("wren", 1)).is_ok(), "they lost the key they came back with");
}

#[test]
fn room_given_to_one_who_is_let_in_again_is_kept() {
    let (_temp, writers, wren, turn) = admitted();
    writers.rewrite(&turn, &wren, |writer| writer.gone = Some(Gone::Closed)).unwrap();
    let back = || writers.reopen(&wren, jiff::Timestamp::MIN).unwrap();
    let room = |turn: &Hold| writers.rewrite(turn, &wren, |writer| writer.room = ROOM).unwrap();
    assert!(matches!(overtaken(turn, back, room), Return::Back));
    let writer = writers.find(&wren).unwrap().unwrap();
    assert_eq!((writer.gone, writer.room), (None, ROOM));
}
