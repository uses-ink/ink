mod folder;

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::os::linux::net::SocketAddrExt as _;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::process::{Command, Stdio};

use camino::Utf8PathBuf;
use rustix::fs::MemfdFlags;
use rustix::process::{
    PidfdFlags, PidfdGetfdFlags, Resource, getrlimit, pidfd_getfd, pidfd_open, prlimit, setpriority_process,
    test_kill_process,
};

use landlock::ABI;
use model::Confine;

use super::Reach;

/// Runs `work` on a thread kept to `read` and `write` of a folder that also holds `other`, each with a file `a`: as this
/// system can, and as the oldest one can that will do.
fn kept(work: impl Fn(Utf8PathBuf) + Clone + Send + 'static) {
    for most in [ABI::V10, ABI::V2] {
        within(most, work.clone());
    }
}

fn within(most: ABI, work: impl Fn(Utf8PathBuf) + Send + 'static) {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    for folder in ["read", "write", "other"] {
        std::fs::create_dir(root.join(folder)).unwrap();
        std::fs::write(root.join(folder).join("a"), folder).unwrap();
    }
    let within = root.clone();
    let thread = std::thread::spawn(move || {
        let reach = Reach { read: vec![within.join("read")], write: vec![within.join("write")] };
        let lacks = reach.within(Confine::Full, most).unwrap();
        assert!(lacks.is_empty(), "{lacks:?}");
        work(within);
    });
    thread.join().unwrap();
}

fn denied<T: std::fmt::Debug>(done: std::io::Result<T>) {
    assert_eq!(done.unwrap_err().kind(), ErrorKind::PermissionDenied);
}

#[test]
fn a_folder_is_read_or_changed_as_it_was_given() {
    kept(|root| {
        assert_eq!(std::fs::read_to_string(root.join("read/a")).unwrap(), "read");
        std::fs::create_dir_all(root.join("write/b/c")).unwrap();
        std::fs::rename(root.join("write/a"), root.join("write/b/c/a")).unwrap();
        std::fs::write(root.join("write/b/c/a"), "again").unwrap();
        std::fs::remove_dir_all(root.join("write/b")).unwrap();
    });
}

#[test]
fn it_is_the_first_to_go_when_memory_is_short() {
    kept(|root| denied(std::fs::read(root)));
    assert_eq!(std::fs::read_to_string("/proc/self/oom_score_adj").unwrap().trim(), "1000");
}

#[test]
fn nothing_else_is_reached() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let name = SocketAddr::from_abstract_name(format!("ink-test-{}", std::process::id())).unwrap();
    let _socket = UnixListener::bind_addr(&name).unwrap();
    kept(move |root| {
        denied(std::fs::read(root.join("other/a")));
        denied(std::fs::read_dir(&root));
        denied(std::fs::write(root.join("read/a"), "x"));
        denied(std::fs::remove_file(root.join("other/a")));
        denied(std::fs::rename(root.join("write/a"), root.join("read/b")));
        std::os::unix::fs::symlink(root.join("other/a"), root.join("write/link")).unwrap_err();
        denied(Command::new("/bin/sh").arg("-c").arg("true").status());
        denied(TcpStream::connect(address));
        denied(UnixStream::connect_addr(&name));
        // What is started from here is kept to it too.
        std::thread::spawn(move || denied(std::fs::read(root.join("other/a")))).join().unwrap();
    });
}

#[test]
fn a_build_starts_no_process_and_takes_no_memory_its_limit_does_not_count() {
    kept(|_| {
        // Landlock answers `EACCES`; that a process cannot even be started is `EPERM`.
        let started = Command::new("/bin/true").status();
        assert_eq!(started.unwrap_err().raw_os_error(), Some(libc::EPERM));
        denied(rustix::fs::memfd_create("x", MemfdFlags::empty()).map_err(Into::into));
        denied(UdpSocket::bind("127.0.0.1:0"));
        denied(UnixStream::pair());
        std::thread::spawn(|| ()).join().unwrap();
    });
}

#[test]
fn no_other_process_is_reached_into() {
    let mut other = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
    let pid = rustix::process::Pid::from_child(&other);
    let reach = move || {
        let other = pidfd_open(pid, PidfdFlags::empty())?;
        Ok(pidfd_getfd(other, 0, PidfdGetfdFlags::empty()).map(drop)?)
    };
    reach().unwrap();
    kept(move |_| denied(reach()));
    // Nor slowed down or starved: it may be the server.
    let starve = move || prlimit(Some(pid), Resource::Nofile, getrlimit(Resource::Nofile)).map_err(Into::into);
    let slow = move || setpriority_process(Some(pid), 19).map_err(Into::into);
    // Asks whether it could be sent a signal, and sends none.
    let end = move || test_kill_process(pid).map_err(Into::into);
    starve().unwrap();
    slow().unwrap();
    end().unwrap();
    kept(move |_| {
        denied(starve());
        denied(slow());
        denied(end());
    });
    // What it may take itself is for the server to say.
    let more = || prlimit(None, Resource::Data, getrlimit(Resource::Data)).map_err(Into::into);
    more().unwrap();
    kept(move |_| denied(more()));
    drop(other.stdin.take());
    other.wait().unwrap();
}

#[test]
fn a_folder_that_is_not_there_is_no_way_around_it() {
    let thread = std::thread::spawn(|| {
        for confine in [Confine::Full, Confine::Most] {
            assert!(Reach { read: vec!["/nowhere".into()], write: Vec::new() }.keep(confine).is_err());
        }
    });
    thread.join().unwrap();
}

/// Landlock says nothing of these on any system, so without the call filter a build could shut the server out of its own files.
#[test]
fn what_a_file_is_like_is_not_changed_by_name() {
    use std::os::unix::fs::PermissionsExt as _;
    kept(|root| {
        for file in ["other/a", "read/a", "write/a"].map(|file| root.join(file)) {
            denied(std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)));
            let now = rustix::fs::Timespec { tv_sec: 0, tv_nsec: rustix::fs::UTIME_NOW };
            let times = rustix::fs::Timestamps { last_access: now, last_modification: now };
            let flags = rustix::fs::AtFlags::empty();
            denied(rustix::fs::utimensat(rustix::fs::CWD, file.as_std_path(), &times, flags).map_err(Into::into));
        }
        // The cache does this to what it holds open.
        std::fs::File::open(root.join("write/a")).unwrap().set_modified(std::time::SystemTime::UNIX_EPOCH).unwrap();
    });
}

/// Landlock only says so since Linux 6.2: a file opened to be read, or for neither, can be made empty as it is opened.
#[test]
fn no_file_is_made_empty_that_may_only_be_read() {
    use rustix::fs::{CWD, Mode, OFlags, openat};
    kept(|root| {
        let neither = OFlags::WRONLY | OFlags::RDWR;
        for flags in [OFlags::RDONLY | OFlags::TRUNC, neither | OFlags::TRUNC, neither] {
            for file in ["read/a", "other/a"] {
                denied(openat(CWD, root.join(file).as_std_path(), flags, Mode::empty()).map_err(Into::into));
            }
        }
        assert_eq!(std::fs::read_to_string(root.join("read/a")).unwrap(), "read");
        std::fs::write(root.join("write/a"), "").unwrap();
    });
}

/// A build that breaks a promise of its own gives up with a signal to itself.
#[test]
fn it_may_still_end_itself() {
    kept(|_| {
        test_kill_process(rustix::process::getpid()).unwrap();
        // 0 is the whole group, the server with it.
        denied(rustix::process::test_kill_current_process_group().map_err(Into::into));
    });
}
