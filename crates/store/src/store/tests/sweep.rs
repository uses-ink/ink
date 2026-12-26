use model::Coded as _;

use super::super::Swept;
use super::{Folder, avif, fetch};
use crate::key::{Key, Space};

#[test]
fn what_was_read_last_outlives_a_sweep() {
    let folder = Folder::new();
    let shelf = folder.open();
    let paths = [16, 32].map(|width| {
        fetch(&shelf, &avif(width));
        shelf.store().path(&Key::of(&Space::Public, &avif(width)))
    });
    for (path, second) in paths.iter().zip([1, 2]) {
        let object = std::fs::File::options().append(true).open(path).unwrap();
        object.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(second)).unwrap();
    }
    fetch(&folder.open(), &avif(16));
    assert_eq!(shelf.store().sweep(std::fs::metadata(&paths[0]).unwrap().len()).unwrap().objects, 1);
    assert!(paths[0].exists() && !paths[1].exists());
}

#[test]
fn a_store_emptied_by_hand_is_swept_and_one_that_cannot_be_read_says_so() {
    let folder = Folder::new();
    let shelf = folder.open();
    fetch(&shelf, &avif(16));
    let objects = folder.0.path().join("v1/obj");
    std::fs::remove_dir_all(&objects).unwrap();
    assert_eq!(shelf.store().sweep(0).unwrap(), Swept::default());
    fetch(&shelf, &avif(32));
    std::fs::remove_dir_all(&objects).unwrap();
    std::fs::write(&objects, "no folder").unwrap();
    let refused = shelf.store().sweep(0).unwrap_err();
    assert_eq!(refused.code(), "store.read");
    assert!(refused.help().starts_with("check "), "{}", refused.help());
}

#[test]
fn a_sweep_drops_the_least_recently_used_until_the_store_fits() {
    let folder = Folder::new();
    let shelf = folder.open();
    assert_eq!(shelf.store().sweep(0).unwrap(), Swept::default(), "nothing was written yet");
    let size = |width| u64::try_from(fetch(&shelf, &avif(width)).len() + 32).unwrap();
    let sizes = [16, 32, 64].map(size);
    for (width, age) in [(16, 1), (32, 3), (64, 2)] {
        let object = std::fs::File::options()
            .append(true)
            .open(shelf.store().path(&Key::of(&Space::Public, &avif(width))))
            .unwrap();
        object.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(100 - age)).unwrap();
    }
    assert_eq!(shelf.store().sweep(sizes.iter().sum()).unwrap(), Swept::default());
    let swept = shelf.store().sweep(sizes[0]).unwrap();
    assert_eq!(swept, Swept { objects: 2, bytes: sizes[1] + sizes[2] });
    assert!(shelf.find(&avif(16)).is_some() && shelf.find(&avif(32)).is_none() && shelf.find(&avif(64)).is_none());
}

#[test]
fn a_sweep_looks_at_no_object_while_what_was_written_fits() {
    let folder = Folder::new();
    let shelf = folder.open();
    let size = |width| u64::try_from(fetch(&shelf, &avif(width)).len() + 32).unwrap();
    let most = size(16) + size(32);
    // Nothing but a look at this would find it.
    let stray = folder.0.path().join("v1/obj/stray");
    std::fs::write(&stray, [0; 500]).unwrap();
    assert_eq!(shelf.store().sweep(most).unwrap(), Swept::default());
    assert!(folder.open().store().sweep(most - 1).unwrap().objects > 0);
    assert!(!stray.exists() || shelf.find(&avif(16)).is_none());
}

#[test]
fn a_sweep_leaves_a_store_someone_is_writing_to() {
    let folder = Folder::new();
    let shelf = folder.open();
    fetch(&shelf, &avif(16));
    let writer = std::fs::File::open(folder.0.path().join("v1/lock")).unwrap();
    writer.lock_shared().unwrap();
    assert_eq!(shelf.store().sweep(0).unwrap(), Swept::default());
    drop(writer);
    assert_eq!(shelf.store().sweep(0).unwrap().objects, 1);
}

#[test]
fn a_sweep_that_cannot_remove_an_object_says_so() {
    let folder = Folder::new();
    let shelf = folder.open();
    fetch(&shelf, &avif(16));
    let path = shelf.store().path(&Key::of(&Space::Public, &avif(16)));
    let within = path.parent().unwrap();
    let may = |mode| std::fs::set_permissions(within, std::os::unix::fs::PermissionsExt::from_mode(mode)).unwrap();
    may(0o500);
    let refused = shelf.store().sweep(0);
    may(0o700);
    assert_eq!(refused.unwrap_err().code(), "store.write");
}
