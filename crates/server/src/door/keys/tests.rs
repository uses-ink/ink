use std::num::NonZeroU32;

use camino::Utf8PathBuf;
use russh::keys::ssh_key::HashAlg;
use russh::keys::{Algorithm, PrivateKey};
use tokio::sync::oneshot::error::TryRecvError;

use super::{Account, Door, Shut, Which};
use crate::door::Terms;
use crate::{Github, Layout, Writers};

#[test]
fn two_computers_that_shut_each_other_out_leave_one_in() {
    let temp = tempfile::tempdir().unwrap();
    let writers = Writers::new(Layout::new(Utf8PathBuf::from_path_buf(temp.path().to_owned()).unwrap()));
    let github = Github::new("http://localhost".parse().unwrap());
    let door =
        Door::new(writers, Some(github), Terms { tries: NonZeroU32::MIN, gifts: 0, names: 10, keys: 3, contact: None });
    let [old, new] = [(); 2].map(|()| {
        let mut key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap().public_key().clone();
        let account = Account { handle: "wren".parse().unwrap(), key: key.clone() };
        // As the host gives it: a client never shows the comment.
        key.set_comment("wren@home");
        door.writers.admit(&Account { key, ..account.clone() }).unwrap();
        account
    });
    let print = |account: &Account| Which::Print(account.key.fingerprint(HashAlg::Sha256));
    door.part(&old, &print(&new)).unwrap();
    // Its connection may be open still.
    assert!(matches!(door.part(&new, &print(&old)), Err(Shut::Out)));
    // One whose key became another's while it waited is told so.
    let key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap().public_key().clone();
    let mut wait = door.wait(Account { handle: old.handle.clone(), key: key.clone() }).unwrap();
    door.writers.admit(&Account { handle: "mira".parse().unwrap(), key }).unwrap();
    assert!(matches!(door.pair(&old, &wait.code, None), Err(Shut::Elsewhere(_))));
    assert_eq!(wait.told.try_recv(), Err(TryRecvError::Closed));
    assert!(matches!(door.pair(&new, &"tidy-otter".parse().unwrap(), None), Err(Shut::Out)));
    assert!(matches!(*door.keys(&old.handle).unwrap(), [ref key] if old.holds(key)));
    // A name that is broken is no reason to keep a writer from their computers.
    for label in std::fs::read_dir(temp.path().join("labels")).unwrap() {
        std::fs::write(label.unwrap().path(), "{").unwrap();
    }
    let all = door.computers(&old).unwrap();
    assert_eq!(all.iter().map(|one| one.label.name.as_str()).collect::<Vec<_>>(), ["computer-1"]);
}
