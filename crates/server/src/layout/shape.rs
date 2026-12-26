//! The bytes of every kind of file the server keeps, and that the folders of every layout there has been are read.
//!
//! A snapshot that changes is a change of layout: a server from before refuses a field it does not know. It gets a new
//! number with an upgrade, and a folder of its own made by `tests/ssh/folder.rs`.

use std::fmt::Debug;

use camino::{Utf8Path, Utf8PathBuf};
use jiff::Timestamp;
use jiff::civil::date;
use model::{Secret, Size};
use russh::keys::PrivateKey;
use russh::keys::ssh_key::private::Ed25519Keypair;
use serde::Serialize;
use serde::de::DeserializeOwned;
use strum::VariantArray as _;

use super::Layout;
use super::upgrade::{Number, UPGRADES};
use super::writer::Own;
use crate::front::{Book, Found, Served, State, Tie, Whose};
use crate::kept::Kept;
use crate::keys::{Account, Label};
use crate::reads::{Aged, Count, Day, Hit, Leap, Named, Source, Uptime};
use crate::writers::{Gone, Open, Writer};

/// Where the files of one kind are.
#[derive(Debug, Clone, Copy)]
enum Place {
    /// One in each writer's own folder.
    Own,
    /// All in this folder.
    In(&'static str),
    /// One, beside all the folders.
    Root,
    /// One, beside the folders of what can be made again.
    Scratch,
}

/// One kind of kept file: where they are, one of them with all there may be in it, and whether a file reads as one.
struct Sort {
    name: String,
    place: Place,
    written: String,
    read: fn(Utf8PathBuf),
}

impl Sort {
    fn of<T: Serialize + DeserializeOwned + PartialEq + Debug>(name: &str, place: Place, samples: &[T]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let folder = Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap();
        let written = samples.iter().enumerate().map(|(n, sample)| {
            let kept = Kept::<T>::at(folder.join(n.to_string()));
            assert!(kept.create(sample).unwrap());
            assert_eq!(kept.read().unwrap().as_ref(), Some(sample));
            std::fs::read_to_string(folder.join(n.to_string())).unwrap()
        });
        let written = written.collect::<Vec<_>>().join("\n");
        Self { name: name.to_owned(), place, written, read: |path| drop(Kept::<T>::at(path).read().unwrap().unwrap()) }
    }

    /// Those there are in the folder of a server.
    fn files(&self, root: &Utf8Path) -> Vec<Utf8PathBuf> {
        let all = |folder: Utf8PathBuf| -> Vec<_> {
            folder.read_dir_utf8().map_or_else(|_| Vec::new(), |all| all.map(|one| one.unwrap().into_path()).collect())
        };
        let mut files = match self.place {
            Place::Own => all(Layout::new(root).writers()).into_iter().map(|own| own.join(&self.name)).collect(),
            Place::In(folder) => all(root.join(folder)),
            Place::Root => vec![root.join(&self.name)],
            Place::Scratch => vec![Layout::new(root).scratch().join(&self.name)],
        };
        files.retain(|file| file.exists());
        files
    }
}

/// Every kind there is. Something new of a writer's does not compile until it is said here what it holds.
fn sorts() -> Vec<Sort> {
    let [wren, robin] = ["wren", "robin"].map(|name| name.parse::<model::Handle>().unwrap());
    let key = PrivateKey::from(Ed25519Keypair::from_seed(&[7; 32])).public_key().clone();
    let at: Timestamp = "2026-12-26T12:00:00Z".parse().unwrap();
    let invite: crate::writers::Invite = "oddly-calmly-tidy-otter".parse().unwrap();
    let front: model::Front = "blog.wren.test".parse().unwrap();
    let own = |own: Own| {
        let name = own.as_ref();
        match own {
            Own::About => {
                let writer = |gone| Writer {
                    from: Some(robin.clone()),
                    invites: vec![invite.clone()],
                    gone,
                    room: Some(Size(1 << 30)),
                };
                let gone = [None, Some(Gone::Closed), Some(Gone::Left)];
                Some(Sort::of(name, Place::Own, &gone.map(writer)))
            }
            Own::Reads => {
                let (now, hi): (_, model::Route) = (date(2026, 12, 26).at(12, 0, 0, 0), "/hi/".parse().unwrap());
                let host = Source::Host(Named::read("news.test").unwrap());
                let mut count = Count::default();
                count.note(now, Hit::Read(hi.clone(), host.clone()));
                count.note(now, Hit::Read(hi.clone(), Source::Own));
                count.note(now, Hit::Lost(hi.clone(), host));
                count.note(now, Hit::Lost(hi.clone(), Source::Own));
                count.note(now, Hit::Lost(hi, Source::Unsaid));
                count.note(now, Hit::Feed("Feedly".parse().unwrap(), 12));
                Some(Sort::of(name, Place::Own, &[count]))
            }
            Own::Domain => {
                let tie =
                    |state, found| Tie { name: front.clone(), state, since: at, wrong: Some(at), found, twin: true };
                let served = vec![Served { name: front.clone(), at }];
                let found = [
                    Found::Theirs,
                    Found::Nothing,
                    Found::Address,
                    Found::Elsewhere("pages.test".to_owned()),
                    Found::Another(robin.clone()),
                    Found::Forbidden("wren.test".to_owned()),
                    Found::Often,
                    Found::Full,
                    Found::Unnamed,
                    Found::Unpointed,
                    Found::Strays(vec![std::net::Ipv4Addr::new(192, 0, 2, 7).into()]),
                    Found::Several,
                    Found::Doubled("blog.wren.test.wren.test".to_owned()),
                    Found::Blocked,
                    Found::Removed,
                    Found::Off,
                    Found::Silent,
                ];
                let ties = [tie(State::Waiting, None), tie(State::Live, None)];
                let ties = ties.into_iter().chain(found.map(|found| tie(State::Quiet, Some(found))));
                let ties = ties.chain([tie(State::Taken, Some(Found::Removed))]);
                let books: Vec<_> =
                    ties.map(|tie| Book { next: Some(tie.clone()), tie: Some(tie), served: served.clone() }).collect();
                Some(Sort::of(name, Place::Own, &books))
            }
            // What nobody could read, what they sent, as they sent it, and git's own.
            Own::Unread | Own::Folder | Own::Aside | Own::Repo => None,
        }
    };
    let up = Uptime { boot: serde_json::from_str("\"a\"").unwrap(), seconds: 60 };
    let leap = Leap { day: Day(date(2027, 12, 26)), ran: 60, at: up };
    let seen = [None, Some(leap)].map(|leap| Aged { day: Some(Day(date(2026, 12, 26))), leap });
    let mut sorts: Vec<_> = Own::VARIANTS.iter().copied().filter_map(own).collect();
    let account = Account { handle: wren, key };
    let label = |used| Label { name: "laptop".parse().unwrap(), used };
    sorts.extend([
        Sort::of("secret", Place::Root, &[Secret::new([7; 32])]),
        // A start makes it again, and reads the one that is there first.
        Sort::of("ahead", Place::In("scratch/ahead"), &[at]),
        Sort::of("aged", Place::Scratch, &seen),
        Sort::of("keys", Place::In("keys"), &[account]),
        Sort::of("labels", Place::In("labels"), &[label(Some(at)), label(None)]),
        Sort::of("names", Place::In("names"), &[Whose(robin.clone())]),
        Sort::of("blocked", Place::In("blocked"), &[()]),
        Sort::of("invites", Place::In("invites"), &[Open { from: Some(robin) }, Open { from: None }]),
    ]);
    sorts
}

#[test]
fn no_kept_file_changes_shape_without_a_new_number() {
    let number = Number { layout: UPGRADES.known(), to: UPGRADES.known().checked_add(1) };
    let layout = Sort::of("layout", Place::Root, &[number]);
    for Sort { name, written, .. } in sorts().into_iter().chain([layout]) {
        insta::assert_snapshot!(format!("{}-{name}", UPGRADES.known()), written);
    }
}

fn copy(from: &Utf8Path, to: &Utf8Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in from.read_dir_utf8().unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy(entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

#[test]
fn every_kept_file_of_every_layout_there_was_is_read() {
    let layouts = Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layout");
    let folders: Vec<_> = layouts.read_dir_utf8().unwrap().map(Result::unwrap).collect();
    assert!(u32::try_from(folders.len()).unwrap() >= UPGRADES.known().get(), "a layout has no folder of its own");
    for old in folders {
        let temp = tempfile::tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap();
        copy(old.path(), &root);
        Layout::new(&root).claim().unwrap().bring().unwrap();
        for handle in Layout::new(&root).everyone().unwrap().whole().unwrap() {
            assert_eq!(Layout::new(&root).others(&handle).unwrap(), Vec::<Utf8PathBuf>::new());
        }
        let mut read_all = 0;
        for sort in sorts() {
            // A kind that came without a new number is in no folder made before it.
            for file in sort.files(&root) {
                (sort.read)(file);
                read_all += 1;
            }
        }
        assert!(read_all > 0, "{}: nothing was read", old.file_name());
    }
}
