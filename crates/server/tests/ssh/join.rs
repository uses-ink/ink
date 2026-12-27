//! How a stranger becomes a writer.

use std::num::NonZeroU32;

use ink_server::{Account, Door, Github, Shut, Standing, Terms};
use model::{Gate, Handle};

use crate::seat::Seat;
use crate::town::Town;

/// What stands at the end of the screen while each is asked.
const NAME: &str = "name     \u{203a}";
const INVITE: &str = "invite   \u{203a}";

/// What a writer may send, for the docs to say.
const ROOM: home::Room =
    home::Room { file: model::Size(1 << 20), folder: model::Size(1 << 30), files: 100, changes: 10 };

fn handle(text: &str) -> Handle {
    text.parse().unwrap()
}

#[test]
fn an_invited_stranger_gets_a_site() {
    let town = Town::new();
    let invite = town.writers.invite(Some(&handle("wren")), &mut rand::rng()).unwrap();
    let done = town.typed("robin", &format!("robin\r{invite}\r"));
    assert!(done.ok(), "{}{}", done.out, done.err);
    for said in ["yours on github", "from wren", "http://robin.localhost/", "scp -r ./blog/. localhost:/"] {
        assert!(done.out.contains(said), "{said}: {}", done.out);
    }
    assert!(!done.out.contains("rsync") && !done.out.contains("*.md"), "one way to send: {}", done.out);
    assert!(town.ssh("robin", &["hi.md"], b"Hi.\n").ok());
    assert!(town.page("robin", "/hi/").contains("Hi."));
    let status = town.ssh("robin", &[], b"");
    let gifts = town.writers.unused(&handle("robin")).unwrap();
    assert_eq!(gifts.len(), 2);
    assert!(status.out.contains("2 to give"), "{}", status.out);
    assert!(!town.typed("mira", &format!("mira\r{invite}\r")).ok(), "an invite is good once");
}

#[test]
fn signing_up_goes_as_the_front_page_says() {
    let town = Town::new();
    town.admit("mira", "mira");
    let invite = town.writers.invite(Some(&handle("mira")), &mut rand::rng()).unwrap();
    let done = town.typed("robin", &format!("robin\r{invite}\r"));
    // Colours aside, and the names of those who came. What differs by nature is one word of its line.
    let said = anstream::adapter::strip_str(&done.out).to_string().replace("\r\n", "\n");
    let words = |text: &str| -> Vec<Vec<String>> {
        let line = |line: &str| {
            let named = |word: &str| !["SHA256:", "http://", "https://"].iter().any(|start| word.starts_with(start));
            line.split(' ').filter(|word| named(word)).map(str::to_owned).collect()
        };
        text.trim_end().lines().map(line).collect()
    };
    let domain = "https://uses.ink".parse().unwrap();
    let here = home::Here {
        gate: Gate::new(&domain, 22),
        domain,
        github: true,
        contact: None,
        print: "SHA256:x".to_owned(),
        room: ROOM,
        domains: None,
    };
    let said = said
        // First, for one of its words may be robin.
        .replace(&invite.to_string(), "oddly-calmly-tidy-otter")
        .replace("robin", "wren")
        .replace("localhost", "uses.ink");
    assert_eq!(words(&said), words(&home::Home::hello(&here)));
}

#[test]
fn a_name_taken_meanwhile_leaves_the_invite_good() {
    let town = Town::new();
    let github = Github::new("http://127.0.0.1:9".parse().unwrap());
    let door = Door::new(
        town.writers.clone(),
        Some(github),
        Terms { tries: NonZeroU32::MAX, gifts: 0, names: 10, keys: 1, contact: None },
    );
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let account = |name| Account { handle: handle(name), key: Town::key("mira").public_key().clone() };
    let shut = door.enter(&account("wren"), &invite).unwrap_err();
    assert!(matches!(&shut, Shut::Late(name) if *name == handle("wren")) && !shut.again(), "{shut}");
    door.enter(&account("mira"), &invite).unwrap();
}

#[test]
fn a_name_goes_to_who_has_it() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let keys = ["wren", "", "www", "robin", "acme", "moved", "a b", "mira"].join("\r");
    let done = town.typed("mira", &format!("{keys}\rthere-is-no-such\r{invite}\r"));
    for said in [
        "wren is someone's already",
        "www is a name ink keeps for itself",
        "github.com/robin does not list this key",
        "github.com/acme does not list this key",
        "github.com/moved does not list this key",
        "a name has only the letters",
        "that invite is mistyped, or used already",
        "http://mira.localhost/",
    ] {
        assert!(done.out.contains(said), "{said}: {}", done.out);
    }
    assert!(done.ok(), "{}", done.err);
}

#[test]
fn a_name_typed_wrong_is_left_with_enter() {
    let town = Town::new();
    let invite = town.writers.invite(None, &mut rand::rng()).unwrap();
    let mut seat = Seat::at(&town, "mira", "xterm", "join@127.0.0.1");
    seat.asked(NAME).press("mirra\r").asked(INVITE).press("\r");
    seat.asked(NAME).press("mira\r").asked(INVITE).press(&format!("{invite}\r"));
    seat.see("http://mira.localhost/");
    assert_eq!(town.writers.find(&handle("mirra")).unwrap(), None);
}

#[test]
fn going_back_to_the_name_gives_no_more_tries_at_an_invite() {
    let town = Town::new();
    let mut seat = Seat::at(&town, "mira", "xterm", "join@127.0.0.1");
    for wrong in 0..6 {
        if wrong % 2 == 0 {
            seat.asked(NAME).press("mira\r");
        }
        seat.asked(INVITE).press("no-such-old-invite\r");
        if wrong % 2 == 1 && wrong < 5 {
            seat.asked(INVITE).press("\r");
        }
    }
    seat.see("that was the last try");
}

#[test]
fn a_name_is_not_given_while_github_is_silent() {
    let town = Town::new();
    let done = town.typed("mira", "lost\rmira\r");
    assert!(!done.ok() && done.out.contains("github does not say"), "{}", done.out);
    assert_eq!(town.writers.find(&handle("mira")).unwrap(), None);
}

#[test]
fn one_may_leave_or_answer_too_often() {
    let town = Town::new();
    for (keys, says) in [("mi\x03", "bye!"), ("\x04", "bye!"), (&"no such name\r".repeat(9), "the last try")] {
        let done = town.typed("mira", keys);
        assert!(!done.ok() && done.out.contains(says), "{keys:?}: {}", done.out);
    }
}

#[test]
fn signing_up_takes_a_terminal() {
    let town = Town::new();
    let mut client = town.client("ssh", "mira");
    client.arg("join@127.0.0.1");
    let done = Town::feed(client, b"mira\r");
    assert!(!done.ok() && done.err.contains("needs a terminal"), "{}", done.err);
}

#[test]
fn a_host_that_does_not_ask_github_gives_every_free_name() {
    let town = Town::new();
    let door = Door::new(
        town.writers.clone(),
        None,
        Terms { tries: NonZeroU32::MAX, gifts: 0, names: 10, keys: 1, contact: None },
    );
    let key = Town::key("mira").public_key().clone();
    // Someone else's on GitHub, and one it does not answer for.
    for name in ["acme", "lost"] {
        assert_eq!(door.name(name, &key).unwrap(), (handle(name), Standing::Unclaimed));
    }
    assert!(door.name("www", &key).is_err());
}

#[test]
fn a_stranger_is_told_what_to_do() {
    let town = Town::new();
    let done = town.ssh("robin", &["hi.md"], b"# Hello\n");
    assert_eq!(done.code, 1);
    assert!(
        done.err.contains("ink does not know this computer's key\n     ╯ ╰\n\n  its key              SHA256:"),
        "{}",
        done.err
    );
    assert!(done.err.contains("  ssh join@localhost  and give its name\n"), "{}", done.err);
    assert!(!town.scp("robin", &["hi.md"], "/").ok());
}
