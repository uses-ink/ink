use std::fs::File;
use std::io::Read as _;
use std::os::unix::ffi::OsStrExt as _;
use std::process::Stdio;

use rustix::pty::{OpenptFlags, grantpt, openpt, ptsname, unlockpt};

use crate::{KEY, server};

/// A server's folder with a writer who sent a file of this size, more than a pipe holds when it is large.
fn sent(bytes: usize) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::create_dir(folder.path().join("ink")).unwrap();
    std::fs::write(folder.path().join("wren.pub"), KEY).unwrap();
    assert!(server(&folder, &["keys", "add", "wren", "wren.pub"]).output().unwrap().status.success());
    let files = folder.path().join("ink/writers/wren/folder");
    std::fs::create_dir(&files).unwrap();
    std::fs::write(files.join("hi.md"), vec![b'a'; bytes]).unwrap();
    folder
}

#[test]
fn a_tar_goes_to_a_pipe() {
    let folder = sent(2);
    let done = server(&folder, &["writers", "export", "wren"]).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let mut tar = tar::Archive::new(&done.stdout[..]);
    let names: Vec<_> = tar.entries().unwrap().map(|entry| entry.unwrap().path().unwrap().into_owned()).collect();
    assert!(names.iter().any(|name| name.ends_with("folder/hi.md")), "{names:?}");
}

#[test]
fn a_terminal_gets_no_tar() {
    let folder = sent(2);
    let master = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
    grantpt(&master).unwrap();
    unlockpt(&master).unwrap();
    let name = ptsname(&master, Vec::new()).unwrap();
    let terminal = File::options().write(true).open(std::ffi::OsStr::from_bytes(name.as_bytes())).unwrap();
    let done =
        server(&folder, &["writers", "export", "wren"]).stdout(terminal).stderr(Stdio::piped()).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(!done.status.success() && said.contains("server.terminal"), "{said}");
    assert!(said.contains("export wren > wren.tar"), "{said}");
}

#[test]
fn a_disk_that_is_full_makes_it_fail() {
    let folder = sent(1 << 20);
    let full = File::options().write(true).open("/dev/full").unwrap();
    let done = server(&folder, &["writers", "export", "wren"]).stdout(full).stderr(Stdio::piped()).output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(!done.status.success() && said.contains("server.reply"), "{said}");
}

#[test]
fn no_upgrade_and_no_writer_waits_for_whoever_reads_it() {
    let folder = sent(4 << 20);
    let mut export = server(&folder, &["writers", "export", "wren"]).stdout(Stdio::piped()).spawn().unwrap();
    let mut out = export.stdout.take().unwrap();
    out.read_exact(&mut [0]).unwrap();
    // It waits for us now. What an upgrade and a change to the writer take is free.
    for lock in ["ink/layout.lock", "ink/writers/wren"] {
        File::open(folder.path().join(lock)).unwrap().try_lock().expect(lock);
    }
    std::io::copy(&mut out, &mut std::io::sink()).unwrap();
    assert!(export.wait().unwrap().success());
}
