use super::Calls;

impl Calls {
    /// Calls that are refused whatever they ask: they start, reach into or slow down processes, take memory the limit does not
    /// count, open sockets, change or tell what a file is like by its name, or are large parts of the kernel that no build
    /// needs.
    pub(super) const NEVER: &'static [i64] = &[
        libc::SYS_execve,
        libc::SYS_execveat,
        libc::SYS_ptrace,
        libc::SYS_process_vm_readv,
        libc::SYS_process_vm_writev,
        libc::SYS_pidfd_open,
        libc::SYS_pidfd_getfd,
        libc::SYS_process_madvise,
        libc::SYS_process_mrelease,
        libc::SYS_get_robust_list,
        libc::SYS_move_pages,
        libc::SYS_migrate_pages,
        libc::SYS_kcmp,
        libc::SYS_setpriority,
        libc::SYS_setrlimit,
        libc::SYS_ioprio_set,
        libc::SYS_sched_setaffinity,
        libc::SYS_sched_setattr,
        libc::SYS_sched_setparam,
        libc::SYS_sched_setscheduler,
        libc::SYS_memfd_create,
        libc::SYS_memfd_secret,
        libc::SYS_shmget,
        libc::SYS_shmat,
        libc::SYS_msgget,
        libc::SYS_semget,
        libc::SYS_mq_open,
        libc::SYS_socket,
        libc::SYS_socketpair,
        libc::SYS_io_uring_setup,
        libc::SYS_bpf,
        libc::SYS_userfaultfd,
        libc::SYS_perf_event_open,
        libc::SYS_keyctl,
        libc::SYS_add_key,
        libc::SYS_request_key,
        libc::SYS_unshare,
        libc::SYS_setns,
        libc::SYS_mount,
        libc::SYS_open_tree,
        libc::SYS_fsopen,
        libc::SYS_truncate,
        libc::SYS_fchmodat,
        libc::SYS_fchmodat2,
        libc::SYS_fchownat,
        libc::SYS_setxattr,
        libc::SYS_lsetxattr,
        libc::SYS_removexattr,
        libc::SYS_lremovexattr,
        libc::SYS_getxattr,
        libc::SYS_lgetxattr,
        libc::SYS_listxattr,
        libc::SYS_llistxattr,
        Self::SETXATTRAT,
        Self::GETXATTRAT,
        Self::LISTXATTRAT,
        Self::REMOVEXATTRAT,
        Self::FILE_SETATTR,
        libc::SYS_inotify_init1,
        libc::SYS_fanotify_init,
        libc::SYS_tkill,
        libc::SYS_rt_sigqueueinfo,
        libc::SYS_rt_tgsigqueueinfo,
        libc::SYS_pidfd_send_signal,
    ];

    /// New calls `libc` has no names for yet; they have one number on every processor.
    const SETXATTRAT: i64 = 463;
    const GETXATTRAT: i64 = 464;
    const LISTXATTRAT: i64 = 465;
    const REMOVEXATTRAT: i64 = 466;
    const FILE_SETATTR: i64 = 469;

    /// Calls only some processors have.
    #[cfg(target_arch = "x86_64")]
    pub(super) const OLD: &'static [i64] = &[
        libc::SYS_fork,
        libc::SYS_vfork,
        libc::SYS_chmod,
        libc::SYS_chown,
        libc::SYS_lchown,
        libc::SYS_utime,
        libc::SYS_utimes,
        libc::SYS_futimesat,
        libc::SYS_inotify_init,
    ];
    #[cfg(not(target_arch = "x86_64"))]
    pub(super) const OLD: &'static [i64] = &[];
}
