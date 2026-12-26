use std::fs::File;
use std::time::Duration;

use super::{Lock, Unheld};

const SHORT: Lock = Lock::within(Duration::from_millis(50));

/// Each opening of a file is a holder of its own, as another program is.
fn open(temp: &tempfile::TempDir) -> File {
    File::open(temp.path()).unwrap()
}

#[test]
fn one_who_keeps_it_is_not_waited_for_without_end() {
    let temp = tempfile::tempdir().unwrap();
    let held = SHORT.alone(open(&temp)).unwrap();
    assert!(matches!(SHORT.alone(open(&temp)), Err(Unheld::Taken)));
    assert!(matches!(SHORT.beside(open(&temp)), Err(Unheld::Taken)));
    drop(held);
    SHORT.alone(open(&temp)).unwrap();
}

#[test]
fn those_beside_each_other_keep_out_whoever_wants_it_alone() {
    let temp = tempfile::tempdir().unwrap();
    let _first = SHORT.beside(open(&temp)).unwrap();
    let _second = SHORT.beside(open(&temp)).unwrap();
    assert!(matches!(SHORT.alone(open(&temp)), Err(Unheld::Taken)));
}

#[test]
fn whoever_waits_gets_it_when_it_is_let_go() {
    let temp = tempfile::tempdir().unwrap();
    let held = SHORT.alone(open(&temp)).unwrap();
    let patient = Lock::within(Duration::from_secs(4));
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| patient.alone(open(&temp)).map(drop));
        drop(held);
        waiting.join().unwrap().unwrap();
    });
}
