//! Two who change what is known of one writer at once.

mod keys;

use std::time::Duration;

use disk::Hold;

use super::{Writers, account, town};
use crate::writers::Gone;

/// Asks for `late` while another has their turn, who does `meanwhile` and lets go. What both did has to last. On a machine
/// too slow to start `late` in time this shows less, and never fails for it.
fn overtaken<T: Send>(turn: Hold, late: impl FnOnce() -> T + Send, meanwhile: impl FnOnce(&Hold)) -> T {
    std::thread::scope(|scope| {
        let late = scope.spawn(late);
        // Long enough for it to have looked at all it looks at before its turn.
        std::thread::sleep(Duration::from_millis(100));
        assert!(!late.is_finished(), "it did not wait for its turn");
        meanwhile(&turn);
        drop(turn);
        late.join().unwrap()
    })
}

/// wren, who is here with one key, and whose turn it is.
fn admitted() -> (tempfile::TempDir, Writers, model::Handle, Hold) {
    let (temp, writers) = town();
    writers.admit(&account("wren", 1)).unwrap();
    let wren = "wren".parse().unwrap();
    let turn = writers.held(&wren).unwrap();
    (temp, writers, wren, turn)
}

const ROOM: Option<model::Size> = Some(model::Size(1000));

#[test]
fn room_given_as_someone_goes_does_not_bring_them_back() {
    for gone in [Gone::Left, Gone::Closed] {
        let (_temp, writers, wren, turn) = admitted();
        let go = |turn: &Hold| writers.rewrite(turn, &wren, |writer| writer.gone = Some(gone)).unwrap();
        overtaken(turn, || writers.allow(&wren, ROOM).unwrap(), go);
        let writer = writers.find(&wren).unwrap().unwrap();
        assert_eq!((writer.gone, writer.room), (Some(gone), ROOM));
    }
}

#[test]
fn one_who_goes_as_they_are_given_room_is_gone_and_has_it() {
    for gone in [Gone::Left, Gone::Closed] {
        let (_temp, writers, wren, turn) = admitted();
        let go = || match gone {
            Gone::Left => writers.leave(&wren).unwrap(),
            Gone::Closed => assert_eq!(writers.close(&wren).unwrap(), gone),
        };
        overtaken(turn, go, |turn| writers.rewrite(turn, &wren, |writer| writer.room = ROOM).unwrap());
        let writer = writers.find(&wren).unwrap().unwrap();
        assert_eq!((writer.gone, writer.room), (Some(gone), ROOM));
    }
}

/// In rounds: `join` holds the lock from the record to the key, and one let go too early shows only so, by chance.
#[test]
fn invites_of_a_new_writer_outlast_room_given_as_they_sign_up() {
    let wren: model::Handle = "wren".parse().unwrap();
    let (mut given, mut lost) = (0, 0);
    for _ in 0..200 {
        let (_temp, writers) = town();
        let invite = writers.invite(None, &mut rand::rng()).unwrap();
        let barrier = std::sync::Barrier::new(2);
        let allowed = std::thread::scope(|scope| {
            scope.spawn(|| {
                barrier.wait();
                writers.join(&account("wren", 1), &invite, 3, &mut rand::rng()).unwrap();
            });
            let host = scope.spawn(|| {
                barrier.wait();
                // The host sees them signing up: they are on record before their invites are.
                (0..50).filter(|_| writers.allow(&wren, Some(model::Size(1000))).is_ok()).count()
            });
            host.join().unwrap() > 0
        });
        let writer = writers.find(&wren).unwrap().unwrap();
        given += usize::from(allowed);
        lost += usize::from(allowed && writer.invites.len() != 3);
    }
    assert_eq!(lost, 0, "of {given} given room as they signed up, so many lost their invites");
}

#[test]
fn one_who_leaves_and_is_closed_has_left_whichever_came_first() {
    for first in [Gone::Left, Gone::Closed] {
        let (_temp, writers, wren, turn) = admitted();
        let second = || match first {
            Gone::Left => assert_eq!(writers.close(&wren).unwrap(), Gone::Left),
            Gone::Closed => writers.leave(&wren).unwrap(),
        };
        overtaken(turn, second, |turn| writers.rewrite(turn, &wren, |writer| writer.gone = Some(first)).unwrap());
        assert_eq!(writers.gone(&wren).unwrap(), Some(Gone::Left));
    }
}

/// As the server finishes with one while the host's command deletes them.
#[test]
fn two_who_delete_a_writer_at_once_are_both_done() {
    let (_temp, writers, wren, turn) = admitted();
    writers.rewrite(&turn, &wren, |writer| writer.gone = Some(Gone::Closed)).unwrap();
    overtaken(turn, || writers.delete(&wren).map(drop).unwrap(), |turn| assert!(writers.depart(turn, &wren).unwrap()));
    assert_eq!(writers.keys().list().unwrap().there, []);
}

fn at_once(one: impl FnOnce() + Send, two: impl FnOnce() + Send) {
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            barrier.wait();
            one();
        });
        scope.spawn(|| {
            barrier.wait();
            two();
        });
    });
}
