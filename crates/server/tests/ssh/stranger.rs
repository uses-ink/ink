//! What one is told who ink cannot let in, and what a friend is sent to get in.

use std::process::Command;

use crate::seat::Seat;
use crate::town::{Done, Town};

#[test]
fn a_computer_without_a_key_is_told_to_make_one_and_to_come_again() {
    let town = Town::new();
    let mut client = town.client("ssh", "robin");
    client.args(["-o", "PubkeyAuthentication=no", "127.0.0.1"]);
    let done = Town::feed(client, b"");
    let said = ["ink does not know this computer's key", "ssh-keygen -t ed25519", "press enter at every question"];
    let at: Vec<_> = said.iter().map(|words| done.err.find(words)).collect();
    assert!(at.iter().all(Option::is_some) && at.is_sorted(), "{}", done.err);
    let again = done.err.split_once("press enter").unwrap().1;
    assert!(again.contains("then this again") && again.contains("ssh join@localhost"), "{}", done.err);
    assert!(again.contains("with a site already  ssh join@localhost  and give its name"), "{}", done.err);
}

/// `ssh` with the key of `who` locked by a passphrase that nobody types.
fn locked(town: &Town, who: &str, to: &str) -> Done {
    let mut client = town.client("ssh", who);
    let key = town.temp.path().join(who);
    let mut lock = Command::new("ssh-keygen");
    lock.args(["-q", "-p", "-P", "", "-N", "a passphrase", "-f"]).arg(key);
    assert!(Town::feed(lock, b"").ok());
    client.env("SSH_ASKPASS", "false").env("SSH_ASKPASS_REQUIRE", "force").arg(to);
    Town::feed(client, b"")
}

#[test]
fn a_key_that_could_not_be_used_is_not_taken_for_none() {
    let town = Town::new();
    let done = locked(&town, "robin", "join@127.0.0.1");
    let says = ["this computer has a key, but could not use it", "type its passphrase, or touch it, and try again"];
    assert!(says.iter().all(|words| done.err.contains(words)), "{}", done.err);
    assert!(!done.err.contains("make a key") && !done.err.contains("does not know"), "{}", done.err);
}

#[test]
fn a_writer_whose_key_is_locked_is_not_taken_for_a_stranger() {
    let town = Town::new();
    for to in ["127.0.0.1", "join@127.0.0.1"] {
        let done = locked(&town, "wren", to);
        let says = [
            "this computer's key is known here,",
            "but it could not be used",
            "type its passphrase, or touch it, and try again",
            "forgot it? add this computer anew from one you use ink from",
            "http://localhost/docs/care/computers/",
        ];
        assert!(says.iter().all(|words| done.err.contains(words)), "{to}: {}", done.err);
        assert!(!done.err.contains("not met") && !done.err.contains("wren"), "{to}: {}", done.err);
    }
}
#[test]
fn what_a_friend_is_given_with_an_invite_leads_to_the_page_on_getting_in() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    assert!(town.typed("robin", &format!("robin\r{invite}\r")).ok());
    let listed = town.ssh("robin", &["invites"], b"");
    assert!(listed.out.contains("http://localhost/#join"), "{}", listed.out);
    let mut seat = Seat::new(&town, "robin", "xterm-256color");
    seat.press("6").see("http://localhost/#join");
}
