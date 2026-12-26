use std::process::Command;

use model::Confine;

use super::Calls;
use crate::confine::{Reach, Walls};

/// Whether another program gets such memory: ink's own code has no safe way to ask.
fn taken(flags: &'static str) -> bool {
    let program = format!("import mmap; mmap.mmap(-1, 4096, flags={flags})");
    let run = move || {
        Calls::put(Calls::uncounted().unwrap(), libc::EPERM).unwrap();
        Command::new("python3").args(["-I", "-c", &program]).output().unwrap().status.success()
    };
    std::thread::spawn(run).join().unwrap()
}

/// An answer no system call gives by itself, so one that is refused is told from one that failed.
const NOBODY: i32 = libc::ENOTUNIQ;

/// Which of these calls another program gets an answer to, when asked about process 1 or its own stdout, and for this:
/// ink has no safe way to ask itself.
fn answered(calls: &[(i64, u64)]) -> String {
    let program = "import ctypes, sys\n\
        call = ctypes.CDLL(None, use_errno=True).syscall\n\
        for asked in sys.argv[2:]:\n    \
            number, what = map(int, asked.split(':'))\n    \
            ctypes.set_errno(0)\n    \
            call(ctypes.c_long(number), 1, ctypes.c_long(what), 0, 0, 0)\n    \
            if ctypes.get_errno() != int(sys.argv[1]): print(asked)";
    let mut words = vec!["-I".to_owned(), "-c".to_owned(), program.to_owned(), NOBODY.to_string()];
    words.extend(calls.iter().map(|(call, what)| format!("{call}:{what}")));
    let run = move || {
        let mut refused = Calls::refused().unwrap();
        // What it takes to start the other program; `confine/tests.rs` sees these refused.
        for call in [libc::SYS_execve, libc::SYS_clone] {
            refused.remove(&call).unwrap();
        }
        #[cfg(target_arch = "x86_64")]
        refused.remove(&libc::SYS_vfork).unwrap();
        Calls::put(refused, NOBODY).unwrap();
        Command::new("python3").args(words).output().unwrap()
    };
    let done = std::thread::spawn(run).join().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap()
}

#[test]
fn every_call_a_build_has_no_use_for_is_refused() {
    let started = [
        libc::SYS_execve,
        #[cfg(target_arch = "x86_64")]
        libc::SYS_vfork,
    ];
    let all = Calls::NEVER.iter().chain(Calls::OLD).copied();
    let mut calls: Vec<_> = all.filter(|call| !started.contains(call)).collect();
    calls.extend([libc::SYS_prlimit64, libc::SYS_kill, libc::SYS_tgkill]);
    let calls: Vec<_> = calls.into_iter().map(|call| (call, 0)).collect();
    assert_eq!(answered(&calls), "");
    assert_eq!(answered(&[(libc::SYS_getpid, 0)]), format!("{}:0\n", libc::SYS_getpid));
}

/// A number of a call, which one C library has signed and another not.
fn number(of: impl TryInto<u64, Error: std::fmt::Debug>) -> u64 {
    of.try_into().unwrap()
}

#[test]
fn no_file_that_is_ready_has_another_process_signalled() {
    let (own, ask) = (libc::SYS_fcntl, libc::SYS_ioctl);
    let owners = [(own, Calls::SETOWN), (own, Calls::SETOWN_EX), (ask, Calls::FIOSETOWN), (ask, Calls::SIOCSPGRP)];
    assert_eq!(answered(&owners), "");
    let (get, size) = (u64::from(libc::F_GETFL.cast_unsigned()), number(libc::TIOCGWINSZ));
    assert_eq!(answered(&[(own, get), (ask, size)]), format!("{own}:{get}\n{ask}:{size}\n"));
}

#[test]
fn no_file_is_held_against_who_opens_it_and_no_folder_is_watched() {
    let asked = [Calls::SETLEASE, Calls::NOTIFY].map(|what| (libc::SYS_fcntl, what));
    assert_eq!(answered(&asked), "");
}

#[test]
fn no_thread_starts_once_all_are_there() {
    let run = || {
        Calls::refuse().unwrap();
        let start = || std::thread::Builder::new().spawn(|| ()).map(drop).map_err(|error| error.raw_os_error());
        let (go, wait) = std::sync::mpsc::channel();
        let other = std::thread::spawn(move || wait.recv().map(|()| start()));
        assert_eq!(start(), Ok(()));
        Calls::close().unwrap();
        go.send(()).unwrap();
        [start(), other.join().unwrap().unwrap()]
    };
    // Musl says this whatever the kernel answered.
    let refused = if cfg!(target_env = "musl") { libc::EAGAIN } else { libc::EPERM };
    assert_eq!(std::thread::spawn(run).join().unwrap(), [Err(Some(refused)); 2]);
}

#[test]
fn memory_the_limit_does_not_count_is_not_given() {
    assert!(taken("mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS"));
    assert!(!taken("mmap.MAP_SHARED | mmap.MAP_ANONYMOUS"));
}

#[cfg(target_arch = "x86_64")]
#[test]
fn a_call_has_no_second_number_that_is_let_through() {
    let run = || {
        Calls::twins(NOBODY).unwrap();
        let program = format!(
            "import ctypes, os\n\
             call = ctypes.CDLL(None, use_errno=True).syscall\n\
             call(ctypes.c_long(0x40000000 | {}))\n\
             assert ctypes.get_errno() == {NOBODY}, os.strerror(ctypes.get_errno())",
            libc::SYS_getpid
        );
        Command::new("python3").args(["-I", "-c", &program]).output().unwrap()
    };
    let done = std::thread::spawn(run).join().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
}

#[test]
fn a_process_cannot_even_be_made() {
    let run = || {
        let mut refused = Calls::refused().unwrap();
        // Else it is this that stops it.
        refused.remove(&libc::SYS_execve).unwrap();
        Calls::put(refused, NOBODY).unwrap();
        Calls::put([(libc::SYS_clone3, Vec::new())].into(), libc::ENOSYS).unwrap();
        Command::new("true").status().unwrap_err().raw_os_error()
    };
    assert_eq!(std::thread::spawn(run).join().unwrap(), Some(NOBODY));
}

#[cfg(target_arch = "x86_64")]
#[test]
fn the_old_way_to_open_a_file_makes_none_empty_either() {
    let (read, neither) = (libc::O_TRUNC, libc::O_WRONLY | libc::O_RDWR);
    let flags =
        [read, neither, neither | libc::O_TRUNC].map(|flags| (libc::SYS_open, u64::from(flags.cast_unsigned())));
    assert_eq!(answered(&flags), "");
    assert_eq!(answered(&[(libc::SYS_open, 0)]), format!("{}:0\n", libc::SYS_open));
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
