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
    let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
    assert_eq!(repo.tip(MAIN).unwrap(), None);
    repo.point(MAIN, Some(id), &inbox.takes().unwrap()).unwrap();
    std::fs::write(repo.incoming().join("pack/a.pack"), "left").unwrap();
    let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
    assert_eq!(repo.tip(MAIN).unwrap(), Some(id));
    repo.settle(99).unwrap();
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
        let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
        for ending in ["pack", "idx"] {
            std::fs::write(repo.incoming().join("pack").join(name).with_extension(ending), "four").unwrap();
        }
        let fresh = repo.settle(99).unwrap();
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
    for name in ["six", "four"] {
        let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
        std::fs::write(repo.incoming().join("pack").join(name).with_extension("pack"), "four").unwrap();
        Repo::discard(&repo.settle(99).unwrap().came).unwrap();
    }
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
    drop(Repo::open(&at, &at.with_extension("in")).unwrap());
    for name in ["HEAD.lock", "refs/heads/main.lock", "packed-refs.lock"] {
        std::fs::write(at.join(name), "").unwrap();
    }
    Repo::open(&at, &at.with_extension("in"))
        .unwrap()
        .point(MAIN, Some(ObjectId::from_hex(&[b'1'; 40]).unwrap()), &inbox.takes().unwrap())
        .unwrap();
}

#[test]
fn nothing_is_left_of_what_is_forgotten() {
    let temp = tempfile::tempdir().unwrap();
    let inbox = inbox(&temp);
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
    std::fs::write(repo.incoming().join("pack/a.pack"), "four").unwrap();
    repo.settle(99).unwrap();
    let id = ObjectId::from_hex(&[b'1'; 40]).unwrap();
    repo.publish(id, &inbox.takes().unwrap()).unwrap();
    repo.point(FOLDER, Some(id), &inbox.takes().unwrap()).unwrap();
    assert_eq!(repo.bytes().unwrap(), 4);
    // The program that reads a push may do this to what it unpacks.
    std::fs::create_dir(at.join("objects/shut")).unwrap();
    std::fs::write(at.join("objects/shut/a"), "four").unwrap();
    std::fs::set_permissions(at.join("objects/shut"), std::os::unix::fs::PermissionsExt::from_mode(0o000)).unwrap();
    repo.forget(&inbox.takes().unwrap()).unwrap();
    assert_eq!((repo.tip(MAIN).unwrap(), repo.tip(FOLDER).unwrap(), repo.bytes().unwrap()), (None, None, 0));
}

#[test]
fn a_pack_is_there_before_its_index() {
    let temp = tempfile::tempdir().unwrap();
    let at = Utf8PathBuf::from_path_buf(temp.path().join("repo")).unwrap();
    let repo = Repo::open(&at, &at.with_extension("in")).unwrap();
    for ending in ["idx", "pack"] {
        std::fs::write(repo.incoming().join("pack/a").with_extension(ending), "four").unwrap();
    }
    // A folder stands where the index goes, so that is as far as it comes.
    std::fs::create_dir(at.join("objects/pack/a.idx")).unwrap();
    assert!(repo.settle(99).is_err());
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

#[test]
fn nothing_but_one_pack_and_its_index_is_taken_from_who_reads_a_push() {
    let temp = tempfile::tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
    let at = root.join("repo");
    std::fs::write(root.join("host_key"), "secret").unwrap();
    let after = |leaves: &dyn Fn(&camino::Utf8Path)| {
        let repo = Repo::open(&at, &root.join("in")).unwrap();
        leaves(&repo.incoming().join("pack"));
        (repo.settle(4).is_ok(), std::fs::read_dir(at.join("objects/pack")).unwrap().count())
    };
    let write = |path: Utf8PathBuf, text: &str| std::fs::write(path, text).unwrap();
    assert_eq!(after(&|_| {}), (true, 0));
    assert_eq!(after(&|at| std::os::unix::fs::symlink(root.join("host_key"), at.join("a.pack")).unwrap()), (false, 0));
    assert_eq!(after(&|at| std::fs::create_dir(at.join("a.pack")).unwrap()), (false, 0));
    assert_eq!(after(&|at| write(at.join("a.pack"), "fifth")), (false, 0), "it is longer than what came");
    assert_eq!(
        after(&|at| ["a.pack", "a.idx"].map(|name| write(at.join(name), "for")).into_iter().collect()),
        (false, 0),
        "the two together are longer"
    );
    assert_eq!(
        after(&|at| ["a.pack", "b.pack"].map(|name| write(at.join(name), "four")).into_iter().collect()),
        (false, 0)
    );
    // The pack, its index, and the mark that it is new.
    assert_eq!(
        after(&|at| ["a.pack", "a.idx", "a.sh"].map(|name| write(at.join(name), "tw")).into_iter().collect()),
        (true, 3)
    );
    assert!(!root.join("in").exists(), "what is taken is gone from there");
}
