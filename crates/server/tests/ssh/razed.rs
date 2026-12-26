//! That a site goes when the host closes its writer, whatever a build that was taken over does.

use std::time::Duration;

use model::Handle;
use tokio::time::Instant;

use crate::share::told;
use crate::town::Town;

fn wren() -> Handle {
    "wren".parse().unwrap()
}

#[test]
fn a_site_goes_down_whatever_a_build_left_beside_it() {
    let town = Town::new();
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    // A build may do this, and then whoever deletes the site may not look into it.
    let site = town.layout.site(&wren());
    let shut = site.join("shut");
    std::fs::create_dir(&shut).unwrap();
    std::fs::write(shut.join("a"), "x").unwrap();
    std::fs::set_permissions(&shut, std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    // One that was taken over holds the folder still, and puts all of it back as it goes.
    let (pack, held) = (std::fs::read(site.join("pack")).unwrap(), std::fs::File::open(&site).unwrap());
    let held = std::path::PathBuf::from(format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(&held)));
    let (start, done) = (std::sync::Barrier::new(2), std::sync::atomic::AtomicBool::new(false));
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for name in 0..u64::MAX {
                // Not found, once the folder is deleted.
                if std::fs::write(held.join("pack"), &pack).is_err() || done.load(std::sync::atomic::Ordering::Relaxed)
                {
                    break;
                }
                let _ = std::fs::create_dir(held.join(name.to_string()));
                if name == 9 {
                    start.wait();
                }
            }
        });
        start.wait();
        let closed = town.writers.close(&wren());
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        closed.unwrap();
    });
    assert!(!town.has("wren", "/hi/") && !site.exists());
}

/// Whoever is ready for a next build could go on writing in what is deleted.
#[test]
fn whoever_builds_for_one_who_is_closed_ends_though_their_site_cannot_be_deleted() {
    let mut kept = None;
    let town = Town::with(|host| kept = Some(told(host, "echo $$", ":")));
    assert!(town.ssh("wren", &["hi.md"], b"Hi.\n").ok());
    let ready = std::fs::read_to_string(kept.unwrap().1).unwrap();
    let ready = std::path::Path::new("/proc").join(ready.trim_end());
    assert!(ready.exists());
    let may = |mode| std::os::unix::fs::PermissionsExt::from_mode(mode);
    std::fs::set_permissions(town.layout.builds(), may(0o500)).unwrap();
    town.write("more.md", "More.\n");
    // Closed with something of theirs to build still, by a session that was open.
    let close = format!("!'{}' writers close wren --root '{}/ink'", env!("CARGO_BIN_EXE_ink-server"), town.root());
    let done = town.sftp("wren", &format!("put more.md\n-{close}\n"));
    std::fs::set_permissions(town.layout.builds(), may(0o700)).unwrap();
    assert!(town.has("wren", "/hi/"), "it could not be: {}{}", done.out, done.err);
    let start = Instant::now();
    while ready.exists() {
        assert!(start.elapsed() < Duration::from_secs(3), "it is ready still: {}{}", done.out, done.err);
        std::thread::yield_now();
    }
}

#[test]
fn the_host_closes_and_deletes_one_who_pushed_at_the_same_time() {
    let town = Town::new();
    town.write("repo/hi.md", "Hi.\n");
    for words in
        [&["init", "-q"][..], &["add", "."], &["commit", "-qm", "hi"], &["push", "-q", "ssh://127.0.0.1/", "main"]]
    {
        let done = town.git("repo", words);
        assert!(done.ok(), "{words:?}: {}", done.err);
    }
    town.writers.close(&wren()).unwrap();
    let site = town.layout.site(&wren());
    for left in 0..9 {
        std::fs::create_dir_all(site.join(left.to_string()).join("d/".repeat(200))).unwrap();
    }
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let close = scope.spawn(|| (start.wait(), town.writers.close(&wren()).unwrap()));
        start.wait();
        town.writers.delete(&wren()).unwrap();
        close.join().unwrap();
    });
    for gone in [town.layout.made(&wren()), town.layout.built(&wren()), town.layout.repo(&wren())] {
        assert!(!gone.exists(), "{gone}");
    }
    assert!(!town.layout.folder(&wren()).exists());
}
