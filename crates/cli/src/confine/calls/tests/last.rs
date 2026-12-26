//! The last filter, and a system that has none.

use model::Confine;

use super::super::Calls;
use crate::confine::{Reach, Walls};

#[test]
fn no_thread_starts_once_all_are_there() {
    let run = || {
        Calls::refuse().unwrap();
        let start = || {
            std::thread::Builder::new()
                .spawn(|| ())
                .map(|done| done.join().unwrap())
                .map_err(|error| error.raw_os_error())
        };
        let (go, wait) = std::sync::mpsc::channel();
        let (up, ready) = std::sync::mpsc::channel();
        let other = std::thread::spawn(move || {
            up.send(()).unwrap();
            wait.recv().map(|()| start())
        });
        assert_eq!(start(), Ok(()));
        ready.recv().unwrap();
        Calls::close().unwrap();
        go.send(()).unwrap();
        [start(), other.join().unwrap().unwrap()]
    };
    // Musl says this whatever the kernel answered.
    let refused = if cfg!(target_env = "musl") { libc::EAGAIN } else { libc::EPERM };
    assert_eq!(std::thread::spawn(run).join().unwrap(), [Err(Some(refused)); 2]);
}

/// The limit counts what may be written to, so memory that was filled and then shut would be free.
#[test]
fn memory_that_was_filled_stays_counted() {
    let shut = || memmap2::MmapMut::map_anon(4096).unwrap().make_read_only().map(drop);
    let run = move || {
        Calls::refuse().unwrap();
        shut().unwrap();
        Calls::close().unwrap();
        shut().unwrap_err().raw_os_error()
    };
    assert_eq!(std::thread::spawn(run).join().unwrap(), Some(libc::EPERM));
}

/// The kernel keeps what these ask for, and counts it to nobody.
#[test]
fn a_process_whose_walls_are_up_is_asked_nothing_more() {
    let run = || {
        rustix::thread::name().unwrap();
        Calls::close().unwrap();
        let again = Calls::put([(libc::SYS_sync, Vec::new())].into(), libc::EPERM);
        (rustix::thread::name().map(drop).unwrap_err().raw_os_error(), again.is_err())
    };
    assert_eq!(std::thread::spawn(run).join().unwrap(), (libc::EPERM, true));
}

#[test]
fn a_system_that_takes_no_filter_is_enough_only_for_who_said_so() {
    let alone = |confine| {
        let run = move || {
            Calls::put([(libc::SYS_seccomp, Vec::new())].into(), libc::ENOSYS).unwrap();
            Walls { confine }.alone().is_ok()
        };
        std::thread::spawn(run).join().unwrap()
    };
    assert_eq!([Confine::Full, Confine::Most, Confine::None].map(alone), [false, true, true]);
}

/// Keeps a thread to nothing on a system that has no landlock, and says whether it went on.
fn without(confine: Confine) -> bool {
    let run = move || {
        Calls::put([(libc::SYS_landlock_create_ruleset, Vec::new())].into(), libc::ENOSYS).unwrap();
        let entered = Walls { confine }.enter(&Reach { read: Vec::new(), write: Vec::new() }).is_ok();
        // What can be held is.
        let called = std::net::UdpSocket::bind("127.0.0.1:0").is_err();
        assert_eq!(called, confine != Confine::None);
        entered
    };
    std::thread::spawn(run).join().unwrap()
}

#[test]
fn a_system_that_cannot_hold_all_is_enough_only_for_who_said_so() {
    assert!(!without(Confine::Full));
    assert!(without(Confine::Most));
    assert!(without(Confine::None));
}
