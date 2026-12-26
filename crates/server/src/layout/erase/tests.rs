use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicBool, Ordering};

use camino::Utf8PathBuf;

use model::{Front, Handle};

use super::Layout;
use crate::front::{Book, Fronts, Tie};

/// One upload that comes after the folder is found by its path, and one that had it open before. Neither stops
/// before the writer is gone.
#[test]
fn a_writer_goes_though_their_uploads_never_stop() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let wren = "wren".parse().unwrap();
    std::fs::create_dir_all(layout.writer(&wren)).unwrap();
    let uploads = layout.made(&wren).join("uploads");
    std::fs::create_dir_all(&uploads).unwrap();
    (0..100).for_each(|at| std::fs::write(uploads.join(at.to_string()), "").unwrap());
    let open = std::fs::File::open(&uploads).unwrap();
    let held = Utf8PathBuf::from(format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(&open)));
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for (folder, from) in [(&uploads, 1000), (&held, 1_000_000)] {
            let done = &done;
            scope.spawn(move || {
                let names = (from..from + 100_000).take_while(|_| !done.load(Ordering::Relaxed));
                names.for_each(|at| drop(std::fs::File::create(folder.join(at.to_string()))));
            });
        }
        let gone = layout.erase(&layout.hold(&wren).unwrap().unwrap(), &wren);
        done.store(true, Ordering::Relaxed);
        gone.unwrap();
    });
    assert!(!layout.made(&wren).exists());
    layout.clear().unwrap();
    assert_eq!(discarded(&layout), 0);
}

#[test]
fn what_cannot_be_deleted_at_once_is_out_of_the_way_and_goes_later() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let wren = "wren".parse().unwrap();
    std::fs::create_dir_all(layout.writer(&wren)).unwrap();
    let stuck = layout.made(&wren).join("stuck");
    std::fs::create_dir_all(stuck.join("in")).unwrap();
    std::fs::set_permissions(&stuck, PermissionsExt::from_mode(0o500)).unwrap();
    assert!(!layout.erase(&layout.hold(&wren).unwrap().unwrap(), &wren).unwrap());
    assert!(!layout.made(&wren).exists() && discarded(&layout) == 1);
    assert!(layout.clear().is_err());
    for entry in layout.scratch().read_dir_utf8().unwrap().map(Result::unwrap) {
        let stuck = entry.path().join("stuck");
        if stuck.exists() {
            std::fs::set_permissions(stuck, PermissionsExt::from_mode(0o700)).unwrap();
        }
    }
    layout.clear().unwrap();
    assert_eq!(discarded(&layout), 0);
}

fn discarded(layout: &Layout) -> usize {
    let names = layout.scratch().read_dir_utf8().unwrap().map(Result::unwrap);
    names.filter(|entry| disk::whole::half(entry.file_name())).count()
}

#[test]
fn what_ink_does_not_know_is_left_and_what_was_never_whole_is_not() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let wren = "wren".parse().unwrap();
    let at = |name: &str| layout.writer(&wren).join(name);
    std::fs::create_dir_all(at("folder")).unwrap();
    for name in ["about", "reads", "folder/hi.md", ".half-a", "plan"] {
        std::fs::write(at(name), "something").unwrap();
    }
    layout.erase(&layout.hold(&wren).unwrap().unwrap(), &wren).unwrap();
    assert!(!["reads", "folder", ".half-a"].iter().any(|name| at(name).exists()));
    assert!(at("about").exists() && layout.others(&wren).unwrap() == [at("plan")]);
}

#[test]
fn a_site_is_taken_down_though_their_domain_cannot_be_freed_yet() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let (wren, name): (Handle, Front) = ("wren".parse().unwrap(), "blog.example.com".parse().unwrap());
    std::fs::create_dir_all(layout.site(&wren)).unwrap();
    let fronts = Fronts::new(layout.clone());
    let tie = Tie::new(name, jiff::Timestamp::UNIX_EPOCH);
    fronts.keep(&wren, &Book { tie: Some(tie), ..Book::default() }).unwrap();
    let held = std::fs::File::create(layout.root().join("domains.lock")).unwrap();
    held.lock().unwrap();
    let refused = layout.unpublish(&wren).unwrap_err();
    assert!(crate::Error::changing(&refused), "{refused:?}");
    assert!(!layout.site(&wren).exists());
    drop(held);
    layout.unpublish(&wren).unwrap();
    assert_eq!(fronts.book(&wren).unwrap(), Book::default());
}

/// Builds may have a disk of their own, which takes no change while it is broken.
#[test]
fn who_leaves_takes_what_they_sent_though_the_disk_of_their_site_takes_no_change() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let wren: Handle = "wren".parse().unwrap();
    let theirs = [layout.folder(&wren), layout.repo(&wren), layout.made(&wren), layout.built(&wren)];
    for folder in &theirs {
        std::fs::create_dir_all(folder).unwrap();
    }
    let may = |mode| std::fs::set_permissions(layout.builds(), PermissionsExt::from_mode(mode)).unwrap();
    may(0o500);
    let failed = layout.erase(&layout.hold(&wren).unwrap().unwrap(), &wren);
    may(0o700);
    assert!(failed.is_err() && layout.built(&wren).exists());
    assert!(theirs[..3].iter().all(|folder| !folder.exists()));
    assert!(layout.erase(&layout.hold(&wren).unwrap().unwrap(), &wren).unwrap());
    assert!(!layout.built(&wren).exists());
}
