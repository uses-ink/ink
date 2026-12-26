//! Two who change what is known of one writer at once.

mod keys;

use super::{Writers, account, town};
use crate::writers::Gone;

/// Has both done at once, so many times, and counts how often what the second did is lost.
fn both(
    times: u8,
    first: impl Fn(&Writers, &model::Handle) + Sync,
    lost: impl Fn(&Writers, &model::Handle) -> bool,
) -> usize {
    let wren: model::Handle = "wren".parse().unwrap();
    (0..times)
        .filter(|_| {
            let (_temp, writers) = town();
            writers.admit(&account("wren", 1)).unwrap();
            let barrier = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    barrier.wait();
                    writers.allow(&wren, Some(model::Size(1000))).unwrap();
                });
                scope.spawn(|| {
                    barrier.wait();
                    first(&writers, &wren);
                });
            });
            lost(&writers, &wren)
        })
        .count()
}

#[test]
fn one_who_leaves_while_the_host_gives_room_is_gone() {
    let back = both(200, |writers, wren| writers.leave(wren).unwrap(), |writers, wren| !writers.closed(wren).unwrap());
    assert_eq!(back, 0, "of 200 who left, so many are not marked as gone");
}

#[test]
fn room_given_while_someone_is_closed_is_kept() {
    let lost = both(
        200,
        |writers, wren| {
            writers.close(wren).unwrap();
        },
        |writers, wren| {
            let writer = writers.find(wren).unwrap().unwrap();
            writer.gone.is_none() || writer.room.is_none()
        },
    );
    assert_eq!(lost, 0, "of 200, so many lost one of the two");
}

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
fn one_who_leaves_while_the_host_closes_them_has_left() {
    let wren: model::Handle = "wren".parse().unwrap();
    let closed = (0..200)
        .filter(|_| {
            let (_temp, writers) = town();
            writers.admit(&account("wren", 1)).unwrap();
            at_once(|| drop(writers.leave(&wren)), || drop(writers.close(&wren)));
            writers.gone(&wren).unwrap() != Some(Gone::Left)
        })
        .count();
    assert_eq!(closed, 0, "of 200 who left, so many are on record as closed");
}

/// As the server finishes with one while the host's command deletes them.
#[test]
fn two_who_delete_a_writer_at_once_are_both_done() {
    for round in 0..20 {
        let (_temp, writers) = town();
        let wren: model::Handle = "wren".parse().unwrap();
        (0..20).for_each(|seed| writers.admit(&account("wren", round * 12 + seed)).unwrap());
        writers.close(&wren).unwrap();
        std::thread::scope(|scope| {
            let both = [(); 2].map(|()| scope.spawn(|| writers.delete(&wren)));
            for done in both {
                done.join().unwrap().unwrap();
            }
        });
        assert_eq!(writers.keys().list().unwrap().there, []);
    }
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
