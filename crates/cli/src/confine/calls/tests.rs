mod last;

use std::process::Command;

use super::Calls;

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
        // What it takes to start the other program and hear it; `confine/tests.rs` sees these refused.
        for call in [libc::SYS_execve, libc::SYS_clone, libc::SYS_pipe2] {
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
        libc::SYS_pipe2,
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

/// Written out, for one taken off the list is missed nowhere else: each of these reaches others, or takes what no limit
/// counts.
#[test]
fn the_calls_that_would_hurt_others_most_are_on_the_list() {
    let worst = [
        libc::SYS_ptrace,
        libc::SYS_process_vm_writev,
        libc::SYS_pidfd_getfd,
        libc::SYS_socket,
        libc::SYS_io_uring_setup,
        libc::SYS_bpf,
        libc::SYS_unshare,
        libc::SYS_memfd_create,
        libc::SYS_shmget,
        libc::SYS_landlock_create_ruleset,
        libc::SYS_sync,
    ];
    assert_eq!(answered(&worst.map(|call| (call, 0))), "");
}

#[test]
fn no_file_that_is_ready_has_another_process_signalled() {
    // By the four ways to say who, two of which `libc` has no names for.
    const SETOWN_EX: u64 = 15;
    const FIOSETOWN: u64 = 0x8901;
    const SIOCSPGRP: u64 = 0x8902;
    let (own, ask) = (libc::SYS_fcntl, libc::SYS_ioctl);
    let owners = [(own, of(libc::F_SETOWN)), (own, SETOWN_EX), (ask, FIOSETOWN), (ask, SIOCSPGRP)];
    assert_eq!(answered(&owners), "");
    let (get, size) = (of(libc::F_GETFL), number(libc::TIOCGWINSZ));
    assert_eq!(answered(&[(own, get), (ask, size)]), format!("{own}:{get}\n{ask}:{size}\n"));
}

fn of(command: i32) -> u64 {
    command.cast_unsigned().into()
}

#[test]
fn a_file_is_asked_nothing_that_others_feel_or_the_kernel_keeps() {
    // A lease has whoever opens the file wait for up to 45 seconds, and nothing limits how many parts of one are locked.
    let commands = [libc::F_SETLEASE, libc::F_NOTIFY, libc::F_SETLK, libc::F_OFD_SETLK, libc::F_SETPIPE_SZ];
    assert_eq!(answered(&commands.map(|command| (libc::SYS_fcntl, of(command)))), "");
    assert_eq!(answered(&[(libc::SYS_ioctl, number(libc::FS_IOC_SETFLAGS))]), "");
}

#[test]
fn memory_the_limit_does_not_count_is_not_given() {
    assert!(taken("mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS"));
    assert!(!taken("mmap.MAP_SHARED | mmap.MAP_ANONYMOUS"));
    assert!(!taken("mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | 0x100"), "it grows as a stack does");
}

/// What a later system adds, and the second number that some have for each call.
#[test]
fn a_call_nobody_here_has_heard_of_is_not_let_through() {
    let last = Calls::NEVER.iter().copied().max().unwrap();
    let run = move || {
        Calls::later(NOBODY).unwrap();
        let program = format!(
            "import ctypes\n\
             call = ctypes.CDLL(None, use_errno=True).syscall\n\
             for number in [{last}, {last} + 1, 100000, 0x40000000 | {}]:\n    \
                 ctypes.set_errno(0)\n    \
                 call(ctypes.c_long(number), -1, 0, 0, 0, 0)\n    \
                 print(ctypes.get_errno() == {NOBODY})",
            libc::SYS_getpid
        );
        Command::new("python3").args(["-I", "-c", &program]).output().unwrap()
    };
    let done = std::thread::spawn(run).join().unwrap();
    assert_eq!(String::from_utf8_lossy(&done.stdout), "False\nTrue\nTrue\nTrue\n", "{done:?}");
}

#[test]
fn a_process_cannot_even_be_made() {
    let run = || {
        let mut refused = Calls::refused().unwrap();
        // Else it is one of these that stops it.
        for call in [libc::SYS_execve, libc::SYS_pipe2] {
            refused.remove(&call).unwrap();
        }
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
