//! Calls by their number: those ink knows, and all others.

use std::collections::BTreeMap;
use std::process::Command;

use seccompiler::apply_filter;

use super::super::Calls;
use super::NOBODY;

/// What a later system adds, and the second number that some have for each call.
#[test]
fn a_call_nobody_here_has_heard_of_is_not_let_through() {
    let last = Calls::NEVER.iter().copied().max().unwrap();
    let run = move || {
        apply_filter(&Calls::known(BTreeMap::new(), libc::EPERM, NOBODY).unwrap()).unwrap();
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

/// From 424 on, a call has one number on all processors.
#[test]
fn no_call_up_to_the_last_that_is_known_is_let_through_unseen() {
    // They do nothing to others, and take nothing that is not counted.
    let through = [
        libc::SYS_close_range,
        libc::SYS_faccessat2,
        libc::SYS_epoll_pwait2,
        libc::SYS_futex_waitv,
        libc::SYS_set_mempolicy_home_node,
        // cachestat, futex_wake, futex_wait, futex_requeue, lsm_get_self_attr, lsm_list_modules and mseal.
        451,
        454,
        455,
        456,
        459,
        461,
        462,
    ];
    let unseen = [libc::SYS_clone3, libc::SYS_openat2];
    let last = Calls::NEVER.iter().copied().max().unwrap();
    let known = |call: &i64| Calls::NEVER.contains(call) || through.contains(call) || unseen.contains(call);
    assert_eq!((libc::SYS_pidfd_send_signal..=last).filter(|call| !known(call)).collect::<Vec<_>>(), [0; 0]);
}

/// The old way in has the numbers of another processor: 11 starts a program there, and unmaps memory here.
#[cfg(target_arch = "x86_64")]
#[test]
fn a_call_by_the_numbers_of_another_processor_ends_the_process() {
    use std::os::unix::process::ExitStatusExt as _;

    let run = || {
        apply_filter(&Calls::known(BTreeMap::new(), libc::EPERM, NOBODY).unwrap()).unwrap();
        // Which process it is, asked in 32 bits: mov eax, 20; int 0x80; ret.
        let program = "import ctypes, mmap\n\
            page = mmap.mmap(-1, 4096, prot=mmap.PROT_READ | mmap.PROT_WRITE | mmap.PROT_EXEC)\n\
            page.write(bytes([0xb8, 20, 0, 0, 0, 0xcd, 0x80, 0xc3]))\n\
            ctypes.CFUNCTYPE(ctypes.c_int)(ctypes.addressof(ctypes.c_char.from_buffer(page)))()";
        Command::new("python3").args(["-I", "-c", program]).output().unwrap()
    };
    let done = std::thread::spawn(run).join().unwrap();
    assert_eq!(done.status.signal(), Some(libc::SIGSYS), "{done:?}");
}
