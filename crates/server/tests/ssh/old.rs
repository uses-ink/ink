//! Clients from before RSA keys signed with SHA-2.

use std::process::Command;
use std::sync::Arc;

use russh::client::KeyboardInteractiveAuthResponse;
use russh::keys::{HashAlg, PrivateKey, PrivateKeyWithHashAlg};

use crate::caller::call;
use crate::removed::ask;
use crate::town::Town;

/// A new RSA key of `wren`.
fn rsa(town: &Town) -> Arc<PrivateKey> {
    let path = town.temp.path().join("rsa");
    let mut make = Command::new("ssh-keygen");
    make.args(["-q", "-t", "rsa", "-b", "2048", "-N", "", "-f"]).arg(&path);
    assert!(make.status().unwrap().success());
    let key = PrivateKey::read_openssh_file(&path).unwrap();
    let account = ink_server::Account { handle: "wren".parse().unwrap(), key: key.public_key().clone() };
    town.writers.admit(&account).unwrap();
    Arc::new(key)
}

#[test]
fn an_rsa_key_comes_in_with_sha2_and_not_with_sha1() {
    let town = Town::new();
    let key = rsa(&town);
    town.runtime.block_on(async {
        let signing = |hash| PrivateKeyWithHashAlg::new(Arc::clone(&key), hash);
        for hash in [HashAlg::Sha256, HashAlg::Sha512] {
            assert!(call(&town).await.authenticate_publickey("wren", signing(Some(hash))).await.unwrap().success());
        }
        let mut old = call(&town).await;
        assert!(!old.authenticate_publickey("wren", signing(None)).await.unwrap().success());
        // Without asking first whether the key would do.
        assert!(!old.authenticate_publickey_direct("wren", signing(None)).await.unwrap().success());
        let told = old.authenticate_keyboard_interactive_start("wren", None).await.unwrap();
        assert!(matches!(told, KeyboardInteractiveAuthResponse::Success));
        let said = ask(&old, "late.md", b"# Late\n").await;
        assert!(said.contains("signs with SHA-1") && said.contains("ssh-keygen -t ed25519"), "{said}");
    });
    assert!(!town.has("wren", "/late/"));
}
