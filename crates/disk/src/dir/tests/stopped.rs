//! What a build that did not get to its end leaves to the next one.

use super::*;

#[test]
fn a_site_left_aside_by_a_crash_is_live_again_before_anything_can_fail() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    dir.take(&site()).unwrap();
    std::fs::rename(&root, root.with_file_name(".public.old")).unwrap();
    // Something in the way of the next build makes it fail after the site is back.
    let next = root.with_file_name(".public.next");
    std::fs::create_dir(&next).unwrap();
    std::fs::write(next.join("mine"), "x").unwrap();
    assert!(dir.take(&site()).is_err());
    assert!(root.join("index.html").is_file());
}

#[test]
fn a_file_of_somebodys_in_a_site_left_aside_loses_nothing_of_it() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    dir.take(&site()).unwrap();
    let old = root.with_file_name(".public.old");
    std::fs::rename(&root, &old).unwrap();
    // As a system or a person may leave one in a folder.
    std::fs::write(old.join("mine"), "x").unwrap();
    assert!(matches!(&*dir.take(&site()).unwrap_err(), Error::Foreign { .. }));
    assert!(root.join("index.html").is_file() && root.join("mine").is_file());
}

#[test]
fn a_folder_with_a_file_of_somebodys_is_not_cleared_of_any() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    dir.take(&site()).unwrap();
    let old = root.with_file_name(".public.old");
    std::fs::create_dir(&old).unwrap();
    for name in [".ink-site", "index.html"] {
        std::fs::copy(root.join(name), old.join(name)).unwrap();
    }
    std::fs::write(old.join("mine"), "x").unwrap();
    assert!(matches!(&*dir.take(&site()).unwrap_err(), Error::Foreign { .. }));
    assert!(old.join("index.html").is_file() && old.join(".ink-site").is_file() && old.join("mine").is_file());
}

#[test]
fn a_build_stopped_halfway_is_in_no_ones_way() {
    let (temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    let next = root.with_file_name(".public.next");
    dir.take(&site()).unwrap();
    // As far as each step gets: the mark not yet whole, some of the files, all but the mark deleted.
    let stops: [&dyn Fn(); 3] = [
        &|| std::fs::write(next.join(".ink-site.next"), "{\"abo").unwrap(),
        &|| {
            std::fs::copy(root.join(".ink-site"), next.join(".ink-site")).unwrap();
            std::fs::write(next.join("index.html.gz"), "half of").unwrap();
        },
        &|| {
            std::fs::copy(root.join(".ink-site"), next.join(".ink-site")).unwrap();
        },
    ];
    for stop in stops {
        std::fs::create_dir(&next).unwrap();
        stop();
        assert!(dir.take(&site()).unwrap().is_none());
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
    }
}

#[test]
fn a_site_that_cannot_be_written_leaves_the_next_one_free_to_be() {
    let (_temp, root) = scratch();
    let dir = Dir::new(&root, root.with_file_name("notes"), CHEAP);
    let mut clash = site();
    // A file where another file needs a folder: writing stops in the middle.
    clash.put(Route::file("ink"), Media::Text, b"x".to_vec()).unwrap();
    assert!(matches!(&*dir.take(&clash).unwrap_err(), Error::Write { .. }));
    assert!(root.with_file_name(".public.next").exists());
    dir.take(&site()).unwrap();
}
