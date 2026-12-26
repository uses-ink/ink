//! A word on a bad day: many lines at once, a spent address, no room, a maker who was away.

use russh::keys::agent::AgentIdentity;
use russh::keys::signature::Signer as Signing;
use russh::keys::ssh_key::encoding::Encode as _;
use russh::keys::{HashAlg, ssh_key::Signature};
use russh::{AgentAuthError, Signer};
use tokio::sync::Barrier;

use crate::caller::call;
use crate::device::{computers, roomy, status, word};
use crate::town::Town;

/// Signs as `who` once the server has told all the other lines too that it will hear them.
struct Held<'a>(&'static str, &'a Barrier);

impl Signer for Held<'_> {
    type Error = AgentAuthError;

    async fn auth_sign(
        &mut self,
        _: &AgentIdentity,
        _: Option<HashAlg>,
        mut request: Vec<u8>,
    ) -> Result<Vec<u8>, Self::Error> {
        self.1.wait().await;
        let signature: Signature = Signing::sign(&Town::key(self.0), &request);
        signature.encode_prefixed(&mut request).unwrap();
        Ok(request)
    }
}

#[test]
fn every_line_a_new_device_opens_at_once_gets_in() {
    let town = Town::new();
    let word = word(&town, "wren");
    let asked = Barrier::new(4);
    let line = async || {
        let mut caller = call(&town).await;
        let key = Town::key("phone").public_key().clone();
        let answer = caller.authenticate_publickey_with(word.as_str(), key, None, &mut Held("phone", &asked)).await;
        answer.unwrap().success()
    };
    let lines = town.runtime.block_on(async { tokio::join!(line(), line(), line(), line()) });
    assert_eq!(lines, (true, true, true, true));
    assert_eq!(computers(&town), 2);
}

#[test]
fn a_writer_with_no_room_gets_no_word_and_is_told_which_to_remove() {
    let town = Town::with(|host| host.terms.keys = 2);
    town.admit("wren", "laptop");
    let done = town.ssh("wren", &["keys", "add"], b"");
    assert!(!done.ok() && done.err.contains("2 computers at most"), "{}{}", done.out, done.err);
    assert!(done.err.contains("keys remove computer-"), "{}", done.err);
    assert!(!done.out.contains("sign in"), "{}", done.out);
}

#[test]
fn a_word_is_dead_once_its_maker_was_away_tried_meanwhile_or_not() {
    let town = roomy();
    town.admit("wren", "laptop");
    let made = word(&town, "laptop");
    town.shut_out("laptop");
    town.admit("wren", "laptop");
    assert!(!status(&town, "phone", &made).ok(), "the host took its maker's key and gave it back");
    let made = word(&town, "wren");
    let wren = "wren".parse().unwrap();
    town.writers.close(&wren).unwrap();
    town.writers.reopen(&wren, jiff::Timestamp::UNIX_EPOCH).unwrap();
    assert!(!status(&town, "phone", &made).ok(), "closed and reopened");
}
