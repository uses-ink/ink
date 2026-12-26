use jiff::Timestamp;
use russh::keys::{PrivateKey, PublicKey};
use ssh_key::private::Ed25519Keypair;

use super::{Account, Error, Invite, Return, Writers};
use crate::layout::Layout;

fn key(seed: u8) -> PublicKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32])).public_key().clone()
}

fn account(handle: &str, seed: u8) -> Account {
    Account { handle: handle.parse().unwrap(), key: key(seed) }
}

fn town() -> (tempfile::TempDir, Writers) {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    (temp, Writers::new(layout))
}

mod race;

#[test]
fn an_invite_lets_one_in_who_may_let_in_others() {
    let (_temp, writers) = town();
    let random = &mut rand::rng();
    let first = writers.invite(None, random).unwrap();
    writers.join(&account("mira", 1), &first, 2, random).unwrap();
    let [second, third] = <[Invite; 2]>::try_from(writers.unused(&"mira".parse().unwrap()).unwrap()).unwrap();
    assert_eq!(writers.giver(&second).unwrap().unwrap().as_str(), "mira");
    let wren = writers.join(&account("wren", 2), &second, 0, random).unwrap();
    assert_eq!(wren.from, "mira".parse().ok());
    assert_eq!(writers.unused(&"mira".parse().unwrap()).unwrap(), std::slice::from_ref(&third));
    for used in [&first, &second] {
        let refused = writers.join(&account("robin", 3), used, 0, random).unwrap_err();
        assert_eq!(*refused, Error::Uninvited { invite: used.clone() });
    }
    assert_eq!(writers.find(&"robin".parse().unwrap()).unwrap(), None, "nothing is left of one who did not get in");
    let names: Vec<_> = writers.list().unwrap().there.into_iter().map(|(handle, _)| handle.to_string()).collect();
    assert_eq!(names, ["mira", "wren"]);
    // A key that is someone's gets no second name, and the invite is good for another.
    assert!(matches!(*writers.join(&account("robin", 2), &third, 0, random).unwrap_err(), Error::Taken { .. }));
    assert!(
        writers.list().unwrap().there.iter().all(|(handle, _)| handle.as_str() != "robin"),
        "nothing is left of the try"
    );
    assert!(writers.join(&account("robin", 3), &third, 0, random).is_ok());
}

#[test]
fn a_name_is_had_once_and_some_never() {
    let (_temp, writers) = town();
    writers.admit(&account("wren", 1)).unwrap();
    writers.admit(&account("wren", 2)).unwrap();
    let invite = writers.invite(None, &mut rand::rng()).unwrap();
    let join = |handle| (*writers.join(&account(handle, 3), &invite, 0, &mut rand::rng()).unwrap_err()).clone();
    assert!(matches!(join("wren"), Error::Named { .. }));
    assert!(matches!(join("www"), Error::Reserved { .. }));
    assert!(matches!(*writers.admit(&account("www", 3)).unwrap_err(), Error::Reserved { .. }));
    assert!(writers.giver(&invite).is_ok());
}

#[test]
fn of_many_with_one_invite_one_gets_in() {
    let (_temp, writers) = town();
    let invite = writers.invite(None, &mut rand::rng()).unwrap();
    let came = std::thread::scope(|scope| {
        let all: Vec<_> = (1..=8)
            .map(|n| {
                let (writers, invite) = (&writers, &invite);
                let who = account(&format!("w{n}"), n);
                scope.spawn(move || writers.join(&who, invite, 0, &mut rand::rng()).is_ok())
            })
            .collect();
        all.into_iter().map(|one| one.join().unwrap()).filter(|&came| came).count()
    });
    assert_eq!((came, writers.list().unwrap().there.len()), (1, 1));
}

#[test]
fn one_who_is_closed_keeps_the_name_and_lets_in_nobody() {
    let (_temp, writers) = town();
    let random = &mut rand::rng();
    let first = writers.invite(None, random).unwrap();
    writers.join(&account("mira", 1), &first, 1, random).unwrap();
    let mira = "mira".parse().unwrap();
    let gift = writers.unused(&mira).unwrap().remove(0);
    writers.close(&mira).unwrap();
    assert_eq!(writers.keys.list().unwrap().there, [account("mira", 1)], "or their key could have another name");
    assert!(matches!(*writers.giver(&gift).unwrap_err(), Error::Uninvited { .. }));
    assert_eq!(writers.invites().unwrap().there, [], "one nobody can use is not listed");
    assert!(matches!(*writers.free(&mira).unwrap_err(), Error::Named { .. }));
    assert!(matches!(*writers.admit(&account("mira", 1)).unwrap_err(), Error::Closed { .. }));
    std::fs::remove_file(writers.layout.parted()).unwrap();
    assert_eq!(writers.reopen(&mira, Timestamp::MIN).unwrap(), Return::Back);
    assert!(writers.layout.parted().exists(), "a backup from before has them closed");
    assert!(!writers.layout.ahead(&mira).exists(), "nothing was sent, so there is no site to build");
    std::fs::remove_file(writers.layout.parted()).unwrap();
    assert_eq!(writers.reopen(&mira, Timestamp::MIN).unwrap(), Return::Here);
    assert!(!writers.layout.parted().exists(), "nothing changed, so no backup is asked for");
    assert!(writers.giver(&gift).is_ok());
    writers.leave(&mira).unwrap();
    assert!(matches!(*writers.giver(&gift).unwrap_err(), Error::Uninvited { .. }));
    // One whose server died before all was deleted.
    writers.keys.add(&account("mira", 1)).unwrap();
    std::fs::create_dir_all(writers.layout.folder(&mira)).unwrap();
    writers.finish(&mira).unwrap();
    assert!(writers.keys.list().unwrap().there.is_empty() && !writers.layout.folder(&mira).exists());
    // What the host does meanwhile stops none of it.
    for host in [
        |on: &Writers, who: &_| on.close(who).map(drop),
        |on: &Writers, who: &_| on.delete(who).map(drop),
        |on: &Writers, who: &_| on.reopen(who, Timestamp::MIN).map(drop),
    ] {
        std::fs::create_dir_all(writers.layout.folder(&mira)).unwrap();
        host(&writers, &mira).unwrap();
        assert!(!writers.layout.folder(&mira).exists());
    }
    assert!(matches!(*writers.close(&"robin".parse().unwrap()).unwrap_err(), Error::Nobody { .. }));
}

#[test]
fn the_host_sees_every_open_invite_and_takes_one_back() {
    let (_temp, writers) = town();
    let random = &mut rand::rng();
    let (first, own) = (writers.invite(None, random).unwrap(), writers.invite(None, random).unwrap());
    writers.join(&account("mira", 1), &first, 1, random).unwrap();
    let gift = writers.unused(&"mira".parse().unwrap()).unwrap().remove(0);
    let mut all = [(own.clone(), None), (gift.clone(), "mira".parse().ok())];
    all.sort();
    assert_eq!(writers.invites().unwrap().there, all);
    writers.revoke(&own).unwrap();
    for gone in [&own, &first] {
        assert_eq!(*writers.revoke(gone).unwrap_err(), Error::Uninvited { invite: gone.clone() });
    }
    assert!(writers.join(&account("wren", 2), &own, 0, random).is_err());
    let seen = writers.seen().unwrap().there.remove(0).1;
    assert_eq!((seen.gifts, seen.held, seen.built), (1, None, None));
}

#[test]
fn names_of_mail_and_money_are_kept() {
    let (_temp, writers) = town();
    let money = ["postmaster", "hostmaster", "webmaster", "noreply", "billing", "pay", "plan", "login"];
    let hosts = ["smtp", "imap", "pop", "autodiscover", "autoconfig", "wpad", "ns1", "ns2", "mta-sts"];
    for name in money.into_iter().chain(hosts) {
        let refused = writers.free(&name.parse().unwrap()).unwrap_err();
        assert!(matches!(*refused, crate::error::Error::Reserved { .. }), "{name}: {refused:?}");
    }
}

#[test]
fn one_that_cannot_be_read_takes_nobody_else_from_a_list() {
    let (_temp, writers) = town();
    let random = &mut rand::rng();
    for (who, key) in [("mira", 1), ("wren", 2)] {
        let invite = writers.invite(None, random).unwrap();
        writers.join(&account(who, key), &invite, 2, random).unwrap();
    }
    let own = writers.invite(None, random).unwrap();
    let mira = "mira".parse().unwrap();
    let who = writers.layout.who(&mira);
    std::fs::write(&who, "{").unwrap();
    let keys = writers.layout.keys();
    let hers = keys.join(model::Hash::of(b"another").to_string());
    std::fs::write(&hers, "{").unwrap();
    let names = |bad: &[exn::Exn<Error>]| bad.iter().map(|bad| (**bad).clone()).collect::<Vec<_>>();
    let list = writers.list().unwrap();
    assert_eq!(list.there.iter().map(|(who, _)| who.as_str()).collect::<Vec<_>>(), ["wren"]);
    assert_eq!(names(&list.bad), [Error::Illegible { path: who.clone() }]);
    let invites = writers.invites().unwrap();
    assert!(invites.there.len() == 3 && invites.there.iter().any(|(invite, _)| *invite == own));
    assert_eq!(names(&invites.bad), [Error::Illegible { path: who }], "said once, for both that mira gives");
    let known = writers.keys.list().unwrap();
    assert_eq!((known.there.len(), names(&known.bad)), (2, vec![Error::Illegible { path: hers }]));
    writers.leave(&"wren".parse().unwrap()).unwrap();
    assert_eq!(writers.keys.list().unwrap().there, [account("mira", 1)]);
}

#[test]
fn who_the_writers_are_is_for_this_user_alone() {
    let (temp, writers) = town();
    writers.admit(&account("wren", 1)).unwrap();
    let mode = |name: &str| {
        std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(temp.path().join("ink").join(name)).unwrap().permissions(),
        ) & 0o777
    };
    assert_eq!([mode(""), mode("writers"), mode("writers/wren")], [0o700; 3]);
}

#[test]
fn a_name_that_is_not_to_be_had_leaves_no_folder_behind() {
    let (temp, writers) = town();
    writers.admit(&account("www", 1)).unwrap_err();
    assert!(!temp.path().join("ink/writers/www").exists());
}

#[test]
fn what_someone_sent_goes_to_nobody_with_the_name_when_nothing_says_whose_it_was() {
    let (_temp, writers) = town();
    let wren: model::Handle = "wren".parse().unwrap();
    std::fs::create_dir_all(writers.layout.folder(&wren)).unwrap();
    let who = Error::Illegible { path: writers.layout.who(&wren) };
    assert_eq!(*writers.free(&wren).unwrap_err(), who);
    assert_eq!(*writers.admit(&account("wren", 1)).unwrap_err(), who);
    assert_eq!(writers.list().unwrap().bad.len(), 1);
    assert_eq!(*writers.layout.peopled().unwrap_err(), Error::Illegible { path: writers.layout.writers() });
}
