mod never;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::io;

use linux_raw_sys::ioctl;
use seccompiler::{
    BackendError, BpfProgram, SeccompAction, SeccompCmpArgLen, SeccompCmpOp, SeccompCondition, SeccompFilter,
    SeccompRule, apply_filter, apply_filter_all_threads,
};

/// The system calls a build has no use for, refused to this thread and all it starts from now on.
///
/// Memory is limited for each process, and only what is its own: so a build stays one process, and shares none. The
/// system's landlock may be older than what it says of signals and of files made empty, and none says who may change what
/// a file is like: all of that is refused here.
pub struct Calls;

/// The calls refused, each always or only when one of its rules holds.
type Refused = BTreeMap<i64, Vec<SeccompRule>>;

impl Calls {
    /// Refuses them.
    ///
    /// # Errors
    /// When the system cannot, or ink does not know the calls of its processor.
    pub fn refuse() -> io::Result<()> {
        // These keep what they ask where a filter cannot look; told they are not there, callers use `clone` and `openat`.
        let unseen = Refused::from([(libc::SYS_clone3, Vec::new()), (libc::SYS_openat2, Vec::new())]);
        let known = Self::known(Self::refused().map_err(io::Error::other)?, libc::EPERM, libc::ENOSYS)?;
        apply_filter(&known).map_err(io::Error::other)?;
        Self::put(unseen, libc::ENOSYS)
    }

    /// Refuses to all threads there are to start another, and to take away the right to write to memory: the limit counts
    /// what may be written to, whatever it holds. Each thread does that as it starts, so all of them must be at work by now.
    /// And what puts up such walls, with all else that is asked of the process: some of that takes memory of the kernel.
    ///
    /// # Errors
    /// As [`Self::refuse`].
    pub fn close() -> io::Result<()> {
        apply_filter_all_threads(&Self::program(Self::closed()?, libc::EPERM).map_err(io::Error::other)?)
            .map_err(io::Error::other)
    }

    fn closed() -> io::Result<Refused> {
        let kept = Self::bits(2, libc::PROT_WRITE, 0).map_err(io::Error::other)?;
        let mut closed: Refused =
            [libc::SYS_clone, libc::SYS_prctl, libc::SYS_seccomp].into_iter().map(|call| (call, Vec::new())).collect();
        closed.insert(libc::SYS_mprotect, vec![kept]);
        Ok(closed)
    }

    /// Refuses these with one error, and with another each call that has a number above the last one ink knows: what later
    /// systems add is shut before anyone here has heard of it. So is the second set of numbers some systems have for all
    /// calls of this processor (x32), which are higher still. Both are one program, for only the other part ends a process
    /// that calls as another processor does, whose numbers mean something else.
    fn known(refused: Refused, errno: i32, later: i32) -> io::Result<BpfProgram> {
        use seccompiler::sock_filter;

        let code = |code: u32| u16::try_from(code).map_err(io::Error::other);
        let last = Self::NEVER.iter().copied().max().unwrap_or_default();
        let last = u32::try_from(last).map_err(io::Error::other)?;
        let mut program = vec![
            // The number of the call is the first thing a filter is shown.
            sock_filter { code: code(libc::BPF_LD | libc::BPF_W | libc::BPF_ABS)?, jt: 0, jf: 0, k: 0 },
            sock_filter { code: code(libc::BPF_JMP | libc::BPF_JGT | libc::BPF_K)?, jt: 0, jf: 1, k: last },
            sock_filter {
                code: code(libc::BPF_RET | libc::BPF_K)?,
                jt: 0,
                jf: 0,
                k: libc::SECCOMP_RET_ERRNO | later.cast_unsigned(),
            },
        ];
        program.extend(Self::program(refused, errno).map_err(io::Error::other)?);
        Ok(program)
    }

    fn put(refused: Refused, errno: i32) -> io::Result<()> {
        let program = Self::program(refused, errno).map_err(io::Error::other)?;
        apply_filter(&program).map_err(io::Error::other)
    }

    fn refused() -> Result<Refused, BackendError> {
        let mut refused: Refused = Self::NEVER.iter().chain(Self::OLD).map(|&call| (call, Vec::new())).collect();
        // A thread is a clone too, and may be made.
        refused.insert(libc::SYS_clone, vec![Self::bits(0, libc::CLONE_THREAD, 0)?]);
        // Another process of this user may be the server, whose limits are not a build's to set. 0 is itself, whose limits it
        // may ask for: what it may take is for the server to say.
        let other = SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Ne, 0)?;
        let sets = SeccompCondition::new(2, SeccompCmpArgLen::Qword, SeccompCmpOp::Ne, 0)?;
        refused.insert(libc::SYS_prlimit64, vec![SeccompRule::new(vec![other])?, SeccompRule::new(vec![sets])?]);
        refused.extend(Self::uncounted()?);
        refused.extend(Self::signals()?);
        refused.extend(Self::asked()?);
        refused.extend(Self::files()?);
        Ok(refused)
    }

    /// Signals to any process but itself.
    fn signals() -> Result<Refused, BackendError> {
        let own = u64::from(std::process::id());
        let other = || SeccompCondition::new(0, SeccompCmpArgLen::Dword, SeccompCmpOp::Ne, own);
        Ok(Refused::from([
            (libc::SYS_kill, vec![SeccompRule::new(vec![other()?])?]),
            (libc::SYS_tgkill, vec![SeccompRule::new(vec![other()?])?]),
        ]))
    }

    /// All that can be asked of an open file but what the standard library asks. The rest has others signalled, holds a file
    /// against who opens it, takes memory of the kernel for each lock, or is for one file system alone.
    fn asked() -> Result<Refused, BackendError> {
        let but = |kept: &[u64]| {
            let other = |&kept| SeccompCondition::new(1, SeccompCmpArgLen::Dword, SeccompCmpOp::Ne, kept);
            Ok::<_, BackendError>(vec![SeccompRule::new(kept.iter().map(other).collect::<Result<_, _>>()?)?])
        };
        let of = [libc::F_DUPFD, libc::F_DUPFD_CLOEXEC, libc::F_GETFD, libc::F_SETFD, libc::F_GETFL, libc::F_SETFL];
        // The kernel's own numbers: a C library may have them signed, and one of them is less than nothing then.
        let seen = [ioctl::TCGETS, ioctl::TCGETS2, ioctl::TIOCGWINSZ, ioctl::FIOCLEX, ioctl::FIONBIO];
        Ok(Refused::from([
            (libc::SYS_fcntl, but(&of.map(|kept| kept.cast_unsigned().into()))?),
            (libc::SYS_ioctl, but(&seen.map(u64::from))?),
        ]))
    }

    /// Files made empty as they are opened to be read, or in the fourth way, which is for neither reading nor writing, so
    /// landlock lets any file be opened in it. And times changed by name: what is open already may have its times changed,
    /// as the cache does.
    fn files() -> Result<Refused, BackendError> {
        let empties = |flags: u8| {
            let (way, empty) = (libc::O_WRONLY | libc::O_RDWR, libc::O_TRUNC);
            Ok::<_, BackendError>(vec![Self::bits(flags, way | empty, empty)?, Self::bits(flags, way, way)?])
        };
        let named = SeccompCondition::new(1, SeccompCmpArgLen::Qword, SeccompCmpOp::Ne, 0)?;
        Ok(Refused::from([
            (libc::SYS_openat, empties(2)?),
            #[cfg(target_arch = "x86_64")]
            (libc::SYS_open, empties(1)?),
            (libc::SYS_utimensat, vec![SeccompRule::new(vec![named])?]),
        ]))
    }

    /// Memory that others could share, or that grows as a stack does: the limit counts neither. A file's may be shared, for
    /// the disk has room of its own.
    fn uncounted() -> Result<Refused, BackendError> {
        let (both, grows) = (libc::MAP_SHARED | libc::MAP_ANONYMOUS, libc::MAP_GROWSDOWN);
        Ok(Refused::from([(libc::SYS_mmap, vec![Self::bits(3, both, both)?, Self::bits(3, grows, grows)?])]))
    }

    /// Holds when these bits of an argument are as wanted.
    fn bits(argument: u8, mask: i32, wanted: i32) -> Result<SeccompRule, BackendError> {
        let (mask, wanted) = (u64::from(mask.cast_unsigned()), u64::from(wanted.cast_unsigned()));
        let holds = SeccompCondition::new(argument, SeccompCmpArgLen::Dword, SeccompCmpOp::MaskedEq(mask), wanted)?;
        SeccompRule::new(vec![holds])
    }

    fn program(refused: Refused, errno: i32) -> Result<BpfProgram, BackendError> {
        let answer = SeccompAction::Errno(errno.cast_unsigned());
        SeccompFilter::new(refused, SeccompAction::Allow, answer, std::env::consts::ARCH.try_into()?)?.try_into()
    }
}
