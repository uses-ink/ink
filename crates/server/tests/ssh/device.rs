//! How a device that cannot type at `join@` comes in: it signs in once with a word of its writer.

use std::process::{Command, Stdio};
use std::time::Duration;

use ink_server::Writers;

use crate::town::{Done, Town};

#[path = "device/carried.rs"]
mod carried;
#[path = "device/mends.rs"]
mod mends;
#[path = "device/unlogged.rs"]
mod unlogged;

/// The word in what `keys add` says.
pub fn told(out: &str) -> &str {
    let mut users = out.split_whitespace().filter_map(|word| word.strip_suffix("@localhost"));
    users.find(|user| user.starts_with(|c: char| c.is_ascii_digit())).unwrap_or_else(|| panic!("no word in {out}"))
}

/// The word `who` is told, as it is typed.
pub fn word(town: &Town, who: &str) -> String {
    let done = town.ssh(who, &["keys", "add"], b"");
    assert!(done.ok(), "{}{}", done.out, done.err);
    told(&done.out).to_owned()
}

/// A client of `device` that signs in as `user`.
pub fn client(town: &Town, program: &str, device: &str, user: &str) -> Command {
    let mut client = town.client(program, device);
    client.args(["-o", &format!("User={user}")]);
    client
}

/// `device` asks how the site stands, as `user`.
pub fn status(town: &Town, device: &str, user: &str) -> Done {
    let mut client = client(town, "ssh", device, user);
    client.args(["127.0.0.1", "status"]);
    Town::feed(client, b"")
}

/// How many computers wren has.
pub fn computers(town: &Town) -> usize {
    let list = town.ssh("wren", &["keys"], b"").out;
    list.lines().filter(|line| line.trim_start().starts_with("computer-")).count()
}

/// A town whose writers have room for more computers than a test lets in: the limit refuses nothing by chance.
pub fn roomy() -> Town {
    Town::with(|host| host.terms.keys = 9)
}

#[test]
fn a_device_comes_in_by_its_first_listing_or_upload_with_the_word() {
    let town = roomy();
    let first = word(&town, "wren");
    let mut sftp = client(&town, "sftp", "phone", &first);
    sftp.args(["-b", "-", "127.0.0.1"]);
    town.write("hi.md", "Hi.\n");
    let done = Town::feed(sftp, b"ls\nput hi.md\n");
    assert!(done.ok(), "{}{}", done.out, done.err);
    assert!(town.has("wren", "/hi/"));
    // Any user name will do from then on, the used word too.
    for user in ["someone", &first] {
        assert!(status(&town, "phone", user).ok(), "{user}");
    }
    town.write("yo.md", "Yo.\n");
    let mut scp = client(&town, "scp", "job", &word(&town, "wren").to_uppercase().replace('-', ""));
    scp.args(["yo.md", "127.0.0.1:/"]);
    let done = Town::feed(scp, b"");
    assert!(done.ok(), "{}{}", done.out, done.err);
    assert!(town.has("wren", "/yo/"));
    let list = town.ssh("wren", &["keys"], b"").out;
    assert!(list.contains("computer-2") && list.contains("computer-3"), "{list}");
}

#[test]
fn a_word_lets_in_one_key_and_a_new_word_ends_the_one_before() {
    let town = roomy();
    let (old, new) = (word(&town, "wren"), word(&town, "wren"));
    assert!(!status(&town, "phone", &old).ok(), "the one before is over");
    assert!(status(&town, "phone", &new).ok());
    let late = status(&town, "tablet", &new);
    assert!(!late.ok() && late.err.contains("ink does not know this computer's key"), "{}", late.err);
    assert_eq!(computers(&town), 2);
}

#[test]
fn a_word_is_good_for_as_long_as_a_pairing_waits() {
    let town = Town::with(|host| host.pace.joining = Duration::from_millis(200));
    let word = word(&town, "wren");
    std::thread::sleep(Duration::from_millis(250));
    assert!(!status(&town, "phone", &word).ok());
    assert_eq!(computers(&town), 1);
}

#[test]
fn wrong_words_count_as_tries_and_past_the_rate_the_right_one_is_not_looked_at() {
    let town = Town::with(|host| host.terms.tries = 3.try_into().unwrap());
    let word = word(&town, "wren");
    for wrong in ["11111-11111", "22222-22222", "33333-33333"] {
        assert!(!status(&town, "phone", wrong).ok());
    }
    let right = status(&town, "phone", &word);
    assert!(!right.ok() && right.err.contains("try again in a minute"), "{}", right.err);
    assert_eq!(status(&town, "phone", "44444-44444").err, right.err, "it says nothing of the word");
    assert!(status(&town, "wren", &word).ok(), "one with a site comes in all the same");
    assert_eq!(computers(&town), 1);
}

#[test]
fn a_key_that_has_a_site_goes_to_it_whatever_the_user_name_says() {
    let town = Town::with(|host| (host.terms.tries, host.terms.keys) = (4.try_into().unwrap(), 9));
    town.admit("mira", "mira");
    let used = word(&town, "wren");
    assert!(status(&town, "phone", &used).ok());
    let live = word(&town, "wren");
    let users = [used.as_str(), "11111-11111", &live, "22222-22222", "33333-33333"];
    for user in users {
        let done = status(&town, "mira", user);
        assert!(done.ok() && done.out.contains("mira.localhost"), "{user}: {}{}", done.out, done.err);
        for own in ["wren", "phone"] {
            assert!(status(&town, own, user).ok(), "{user}");
        }
    }
    // None of that was a try: someone at the same address still signs up, and the live word is good still.
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let done = town.typed("robin", &format!("robin\r{invite}\r"));
    assert!(done.ok(), "{}{}", done.out, done.err);
    assert!(status(&town, "tablet", &live).ok());
    assert_eq!(computers(&town), 3);
}

#[test]
fn a_writer_with_no_room_is_told_so_and_the_word_waits() {
    let town = Town::with(|host| host.terms.keys = 2);
    let word = word(&town, "wren");
    town.admit("wren", "laptop");
    let full = status(&town, "tablet", &word);
    assert!(!full.ok() && full.err.contains("2 computers at most"), "{}", full.err);
    assert!(!full.err.contains(&word));
}

#[test]
fn a_word_ends_with_the_computer_that_made_it_and_with_its_writer() {
    let town = roomy();
    assert!(status(&town, "laptop", &word(&town, "wren")).ok());
    let made = word(&town, "laptop");
    assert!(town.ssh("wren", &["keys", "remove", "computer-2"], b"").ok());
    assert!(!status(&town, "phone", &made).ok(), "its maker is removed");
    // Nor once that key is theirs again.
    town.admit("wren", "laptop");
    assert!(!status(&town, "phone", &made).ok(), "it went with the computer");
    let closed = word(&town, "wren");
    town.writers.close(&"wren".parse().unwrap()).unwrap();
    let done = status(&town, "phone", &closed);
    assert!(!done.ok() && done.err.contains("ink does not know this computer's key"), "{}", done.err);
}

#[test]
fn a_word_is_nothing_once_its_writer_has_left() {
    let town = Town::new();
    let word = word(&town, "wren");
    assert!(town.ssh("wren", &["leave", "wren"], b"").ok());
    let done = status(&town, "phone", &word);
    assert!(!done.ok() && done.err.contains("ink does not know this computer's key"), "{}", done.err);
    assert_eq!(Writers::new(town.layout.clone()).list().unwrap().there.len(), 1);
}

#[test]
fn a_key_that_only_shows_its_public_half_is_let_in_nowhere() {
    let town = Town::new();
    let word = word(&town, "wren");
    town.write("shown.pub", &Town::line("phone"));
    let mut ssh = Command::new("ssh");
    ssh.args(["-F", "none", "-o", "IdentitiesOnly=yes", "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=no"]);
    ssh.args(["-o", "UserKnownHostsFile=/dev/null", "-i", "shown.pub", "-p", &town.port.to_string()]);
    ssh.args([&format!("{word}@127.0.0.1"), "status"]).env_remove("SSH_AUTH_SOCK").current_dir(town.temp.path());
    assert!(!Town::feed(ssh, b"").ok());
    assert_eq!(computers(&town), 1);
    assert!(status(&town, "tablet", &word).ok(), "and the word still waits");
}

#[test]
fn of_two_that_come_at_once_with_one_word_one_gets_in() {
    let town = roomy();
    let word = word(&town, "wren");
    let start = |device| {
        let mut client = client(&town, "ssh", device, &word);
        client.args(["127.0.0.1", "status"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        client.spawn().unwrap()
    };
    let both = ["phone", "tablet"].map(start);
    let in_now = both.map(|mut one| one.wait().unwrap().success());
    assert_eq!(in_now.iter().filter(|&&ok| ok).count(), 1, "{in_now:?}");
    assert_eq!(computers(&town), 2);
}
