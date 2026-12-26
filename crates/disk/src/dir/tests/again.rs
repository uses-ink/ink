//! A build writes only what the one before did not.

use std::fs::File;
use std::time::Duration;

use camino::Utf8Path;

use super::*;

const PAGE: [&str; 3] = ["index.html", "index.html.br", "index.html.gz"];

fn dir(root: &Utf8Path, squeeze: Squeeze) -> Dir {
    Dir::new(root, root.with_file_name("notes"), squeeze)
}

/// Which files on the disk these are.
// Only unix numbers its files where `std` can ask, and so do the tests that look which file this is.
#[cfg(unix)]
fn which(root: &Utf8Path) -> [u64; 3] {
    use std::os::unix::fs::MetadataExt as _;
    PAGE.map(|file| std::fs::metadata(root.join(file)).unwrap().ino())
}

#[cfg(unix)]
#[test]
fn a_page_that_is_the_same_is_the_same_file_and_one_that_changed_is_not() {
    let (_temp, root) = scratch();
    dir(&root, CHEAP).take(&site()).unwrap();
    // Held open, so that no new file is given the number of one that is gone.
    let _held = PAGE.map(|file| File::open(root.join(file)).unwrap());
    let first = which(&root);
    let folder = || std::os::unix::fs::MetadataExt::ino(&std::fs::metadata(&root).unwrap());
    let there = folder();
    dir(&root, CHEAP).take(&site()).unwrap();
    assert_eq!((which(&root), folder()), (first, there), "nothing changed, so nothing is written");
    let mut more = site();
    more.put(Route::file("robots.txt"), Media::Text, b"x".to_vec()).unwrap();
    dir(&root, CHEAP).take(&more).unwrap();
    assert_eq!(which(&root), first);
    assert_ne!(folder(), there);
    dir(&root, CHEAP).take(&site()).unwrap();
    assert!(!root.join("robots.txt").exists(), "a page fewer is a change");
    let mut other = Artifacts::within(1 << 20);
    other.put(Route::home(), Media::Html, b"<p>ho</p>".to_vec()).unwrap();
    dir(&root, CHEAP).take(&other).unwrap();
    assert!(which(&root).iter().all(|file| !first.contains(file)));
    assert_eq!(std::fs::read(root.join("index.html")).unwrap(), b"<p>ho</p>");
}

#[test]
fn a_file_changed_by_hand_or_cut_short_is_written_again() {
    let (_temp, root) = scratch();
    dir(&root, CHEAP).take(&site()).unwrap();
    let sound = PAGE.map(|file| std::fs::read(root.join(file)).unwrap());
    let whole = || PAGE.map(|file| std::fs::read(root.join(file)).unwrap()) == sound;
    for file in PAGE {
        let path = root.join(file);
        let done = std::fs::metadata(root.join(".ink-site")).unwrap().modified().unwrap();
        // As long as it was, and later than the build.
        std::fs::write(&path, vec![b'x'; std::fs::read(&path).unwrap().len()]).unwrap();
        File::options().append(true).open(&path).unwrap().set_modified(done + Duration::from_secs(1)).unwrap();
        dir(&root, CHEAP).take(&site()).unwrap();
        assert!(whole(), "{file} was changed");
        // As old as it was, and empty: what a power cut can leave.
        File::create(root.join(file)).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        dir(&root, CHEAP).take(&site()).unwrap();
        assert!(whole(), "{file} was cut short");
    }
}

#[cfg(unix)]
#[test]
fn copies_made_another_way_are_made_again() {
    let (_temp, root) = scratch();
    dir(&root, CHEAP).take(&site()).unwrap();
    let _held = PAGE.map(|file| File::open(root.join(file)).unwrap());
    let first = which(&root);
    dir(&root, Squeeze { gzip: 9, ..CHEAP }).take(&site()).unwrap();
    assert!(which(&root).iter().all(|file| !first.contains(file)));
}
