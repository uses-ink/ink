use std::io::ErrorKind;
use std::num::NonZeroUsize;

use camino::Utf8PathBuf;
use disk::{Inbox, Places, Room};
use gix_hash::ObjectId;

use super::{FOLDER, MAIN, Repo};

/// A folder that takes changes from anyone.
fn inbox(temp: &tempfile::TempDir) -> Inbox {
    let at = Utf8PathBuf::from_path_buf(temp.path().join("folder")).unwrap();
    let room = Room { files: 9, file_bytes: 9, total_bytes: 99, changes: NonZeroUsize::MIN, spare: 0 };
    Inbox::open(Places::under(&at), room).unwrap()
}

#[test]
fn a_ref_is_where_it_was_pointed_until_it_is_forgotten() {
    let temp = tempfile::tempdir().unwrap();
    let inbox = inbox(&temp);
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let id = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    let repo = Repo::open(&at).unwrap();
    assert_eq!(repo.tip(MAIN).unwrap(), None);
    repo.point(MAIN, Some(id), &inbox.takes().unwrap()).unwrap();
    std::fs::write(repo.incoming().join("pack/a.pack"), "left").unwrap();
    let repo = Repo::open(&at).unwrap();
    assert_eq!(repo.tip(MAIN).unwrap(), Some(id));
    repo.settle().unwrap();
    assert_eq!(repo.bytes().unwrap(), 0);
    repo.forget(&inbox.takes().unwrap()).unwrap();
    assert_eq!((repo.tip(MAIN).unwrap(), repo.bytes().unwrap()), (None, 0));
}

#[test]
fn what_was_never_published_makes_way_for_the_next_push() {
    let temp = tempfile::tempdir().unwrap();
    let inbox = inbox(&temp);
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let id = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    let push = |name: &str| {
        let repo = Repo::open(&at).unwrap();
        for ending in ["pack", "idx"] {
            std::fs::write(repo.incoming().join("pack").join(name).with_extension(ending), "four").unwrap();
        }
        let fresh = repo.settle().unwrap();
        Repo::discard(&fresh.before).unwrap();
        repo
    };
    let held =
        |name: &str| ["pack", "idx"].map(|ending| at.join("objects/pack").join(name).with_extension(ending).exists());
    push("one");
    assert_eq!(push("two").bytes().unwrap(), 0, "the next push has all the room");
    assert_eq!((held("one"), held("two")), ([false; 2], [true; 2]));
    push("two").publish(id, &inbox.takes().unwrap()).unwrap();
    push("three");
    let repo = push("four");
    assert_eq!((held("two"), held("three"), held("four")), ([true; 2], [false; 2], [true; 2]));
    assert_eq!(repo.bytes().unwrap(), 8, "what is published counts");
    std::fs::write(repo.incoming().join("pack/six.pack"), "four").unwrap();
    std::fs::write(repo.incoming().join("pack/four.pack"), "four").unwrap();
    Repo::discard(&repo.settle().unwrap().came).unwrap();
    assert_eq!((held("four"), held("six")), ([true; 2], [false; 2]), "only what a push brought goes with it");
    push("two");
    assert_eq!(held("four"), [false; 2]);
    push("five");
    assert_eq!(held("two"), [true; 2], "though it came once more");
}

#[test]
fn a_lock_left_behind_holds_up_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let inbox = inbox(&temp);
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    drop(Repo::open(&at).unwrap());
    for name in ["HEAD.lock", "refs/heads/main.lock", "packed-refs.lock"] {
        std::fs::write(at.join(name), "").unwrap();
    }
    Repo::open(&at)
        .unwrap()
        .point(MAIN, Some(ObjectId::from_hex(&[b'1'; 40]).unwrap()), &inbox.takes().unwrap())
        .unwrap();
}

#[test]
fn nothing_is_left_of_what_is_forgotten() {
    let temp = tempfile::tempdir().unwrap();
    let inbox = inbox(&temp);
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let repo = Repo::open(&at).unwrap();
    std::fs::write(repo.incoming().join("pack/a.pack"), "four").unwrap();
    repo.settle().unwrap();
    let id = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    repo.publish(id, &inbox.takes().unwrap()).unwrap();
    repo.point(FOLDER, Some(id), &inbox.takes().unwrap()).unwrap();
    assert_eq!(repo.bytes().unwrap(), 4);
    repo.forget(&inbox.takes().unwrap()).unwrap();
    assert_eq!((repo.tip(MAIN).unwrap(), repo.tip(FOLDER).unwrap(), repo.bytes().unwrap()), (None, None, 0));
}

#[test]
fn a_pack_is_there_before_its_index() {
    let temp = tempfile::tempdir().unwrap();
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let repo = Repo::open(&at).unwrap();
    for ending in ["idx", "pack"] {
        std::fs::write(repo.incoming().join("pack/a").with_extension(ending), "four").unwrap();
    }
    // A folder stands where the index goes, so that is as far as it comes.
    std::fs::create_dir(at.join("objects/pack/a.idx")).unwrap();
    assert!(repo.settle().is_err());
    assert!(at.join("objects/pack/a.pack").exists());
}

#[test]
fn only_what_is_gone_already_counts_as_deleted() {
    assert!(Repo::absent(Err(ErrorKind::NotFound.into())).is_ok());
    assert!(Repo::absent(Err(ErrorKind::PermissionDenied.into())).is_err());
}

#[test]
fn the_branch_of_the_repository_is_the_one_writers_are_told() {
    assert_eq!(MAIN.strip_prefix("refs/heads/"), Some(model::Gate::BRANCH));
}
