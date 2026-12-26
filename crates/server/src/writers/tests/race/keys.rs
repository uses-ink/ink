//! Who has a key, when two ask at once.

use super::super::{account, town};
use super::at_once;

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

/// Two computers of one writer: one removes the other, which leaves.
#[test]
fn a_removed_computer_that_leaves_at_the_same_moment_takes_nothing_with_it() {
    let (mut left, mut removed) = (0, 0);
    for _ in 0..500 {
        let (_temp, writers) = town();
        let [own, other] = [1, 2].map(|seed| account("wren", seed));
        for account in [&own, &other] {
            writers.admit(account).unwrap();
        }
        let (mut quit, mut part) = (false, false);
        at_once(
            || quit = writers.quit(&other).is_ok(),
            || part = writers.entered(&own).and_then(|_hold| writers.keys().remove(&other.key)).is_ok(),
        );
        assert!(quit != part, "one of the two comes first");
        assert_eq!(writers.closed(&own.handle).unwrap(), quit);
        left += usize::from(quit);
        removed += usize::from(part);
    }
    assert!(left > 0 && removed > 0, "{left} left and {removed} were removed: both were to come first now and then");
}

#[test]
fn finishing_with_one_who_is_let_in_again_meanwhile_leaves_them_alone() {
    let wren: model::Handle = "wren".parse().unwrap();
    let hurt = (0..200)
        .filter(|_| {
            let (_temp, writers) = town();
            writers.admit(&account("wren", 1)).unwrap();
            writers.leave(&wren).unwrap();
            at_once(
                || (0..20).for_each(|_| writers.finish(&wren).unwrap()),
                || {
                    writers.reopen(&wren, jiff::Timestamp::MIN).unwrap();
                    writers.admit(&account("wren", 2)).unwrap();
                },
            );
            writers.keys().list().unwrap().there.len() != 1
        })
        .count();
    assert_eq!(hurt, 0, "of 200, so many lost the key they were just given");
}
