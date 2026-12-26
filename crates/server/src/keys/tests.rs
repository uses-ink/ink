use russh::keys::{PrivateKey, PublicKey};
use ssh_key::private::Ed25519Keypair;

use super::{Account, Error, Keys};
use crate::layout::Layout;

fn key(seed: u8) -> PublicKey {
    PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32])).public_key().clone()
}

#[test]
fn a_key_belongs_to_one_handle_and_a_handle_may_have_many() {
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::new(Layout::new(camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap()));
    let account = |handle: &str, seed| Account { handle: handle.parse().unwrap(), key: key(seed) };
    assert_eq!(keys.list().unwrap().there.len(), 0);
    keys.add(&account("wren", 1)).unwrap();
    keys.add(&account("wren", 2)).unwrap();
    let taken = keys.add(&account("robin", 1)).unwrap_err();
    assert_eq!(*taken, Error::Taken { handle: "wren".parse().unwrap() });
    assert_eq!(keys.find(&key(2)).unwrap().unwrap().as_str(), "wren");
    assert_eq!(keys.find(&key(3)).unwrap(), None);
    assert_eq!(keys.list().unwrap().there.len(), 2);
    keys.remove(&key(1)).unwrap();
    assert_eq!(*keys.remove(&key(1)).unwrap_err(), Error::Stranger);
    keys.add(&account("robin", 1)).unwrap();
}

#[test]
fn what_a_key_says_of_its_owner_is_not_kept() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let keys = Keys::new(layout.clone());
    let mut named = key(1);
    named.set_comment("jenny@home");
    keys.add(&Account { handle: "wren".parse().unwrap(), key: named.clone() }).unwrap();
    let [file] = std::fs::read_dir(layout.keys()).unwrap().collect::<Vec<_>>().try_into().unwrap();
    assert!(!std::fs::read_to_string(file.unwrap().path()).unwrap().contains("jenny"));
    assert_eq!(keys.find(&named).unwrap().unwrap().as_str(), "wren");
}

#[test]
fn the_host_keeps_its_key() {
    let temp = tempfile::tempdir().unwrap();
    let layout = Layout::new(camino::Utf8PathBuf::from_path_buf(temp.path().join("ink")).unwrap());
    let claim = layout.claim().unwrap();
    claim.bring().unwrap();
    let keys = Keys::new(layout.clone());
    let first = keys.host(&mut rand::rng()).unwrap();
    assert_eq!(keys.host(&mut rand::rng()).unwrap().public_key(), first.public_key());
    let mode = std::os::unix::fs::MetadataExt::mode(&std::fs::metadata(layout.host_key()).unwrap());
    assert_eq!(mode & 0o777, 0o600);
}
