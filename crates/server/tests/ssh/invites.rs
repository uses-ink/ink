//! An invite in whatever line it comes, and what comes after it.

use std::num::NonZeroU32;

use ink_server::{Account, Door, Shut, Terms};

use crate::town::Town;

const NONE: &str = "no invite in that line";
const WRONG: &str = "that invite is mistyped, or used already";

fn invite(town: &Town) -> String {
    town.writers.invite(None, &mut rand::rng()).unwrap().to_string()
}

#[test]
fn an_invite_is_found_in_whatever_was_copied_with_it() {
    type Around = fn(&str, &str) -> String;
    let lines: [(&str, Around); 4] = [
        ("robin", |one, _| format!("a one-of-a-kind invite {one}")),
        ("mira", |one, _| format!("here it is {}", one.replace('-', " "))),
        ("lark", |one, _| format!("your invite is {} see you", one.replace('-', " "))),
        ("finch", |one, other| format!("{one} or {other}")),
    ];
    let town = Town::new();
    for (name, around) in lines {
        let line = around(&invite(&town), &invite(&town));
        let done = town.typed(name, &format!("{name}\r{line}\r"));
        assert!(done.ok() && !done.out.contains(WRONG), "{line}: {}", done.out);
    }
}

#[test]
fn ordinary_words_in_a_sentence_cost_no_try() {
    let town = Town::new();
    let stray = "see you there soon\r".repeat(9);
    let done = town.typed("robin", &format!("robin\r{stray}{}\r", invite(&town)));
    assert!(done.ok() && !done.out.contains("mistyped"), "{}", done.out);
    assert_eq!(done.out.matches(NONE).count(), 9, "{}", done.out);
}

#[test]
fn only_a_few_invites_in_a_line_are_tried() {
    let town = Town::new();
    let made: String = ["a", "b", "c", "d", "e"].map(|end| format!("one-two-three-{end} ")).concat();
    let done = town.typed("robin", &format!("robin\r{made}{}\r", invite(&town)));
    assert!(!done.ok() && done.out.contains(WRONG), "{}", done.out);
}

#[test]
fn what_is_pasted_after_the_invite_opens_nothing() {
    let town = Town::new();
    let done = town.typed("robin", &format!("robin\r{}\r{}\r", invite(&town), invite(&town)));
    assert!(done.out.contains("to look around"), "{}", done.out);
    assert!(!done.out.contains("\u{1b}[?1049h"), "{}", done.out);
}

#[test]
fn blank_lines_inside_a_paste_are_passed_over_however_many() {
    let town = Town::new();
    for (name, before) in [("robin", "http://localhost/#join\r\r\r"), ("mira", "\r\r\rhi there!\r\r\r")] {
        let done = town.typed(name, &format!("{name}\r{before}invite: {}\r", invite(&town)));
        assert!(done.ok() && !done.out.contains("a name has"), "{before:?}: {}", done.out);
    }
}

#[test]
fn an_invite_typed_with_blanks_and_one_wrong_word_is_told_so_and_costs_no_try() {
    let town = Town::new();
    let invite = invite(&town);
    let wrong = format!("{}x\r", invite.replace('-', " ")).repeat(9);
    let done = town.typed("robin", &format!("robin\r{wrong}{invite}\r"));
    assert!(done.ok() && !done.out.contains(NONE) && !done.out.contains(WRONG), "{}", done.out);
    let says = "a word of that invite is not right: check it, and type it as word-word-word-word";
    assert_eq!(done.out.matches(says).count(), 9, "{}", done.out);
}

#[test]
fn only_so_many_names_come_by_one_invite_of_the_host_whoever_of_them_asks() {
    let town = Town::with(|host| host.terms.names = 3);
    let from = |who: &str| town.writers.invite(Some(&who.parse().unwrap()), &mut rand::rng()).unwrap().to_string();
    let comes = |who: &str, invite: &str| town.typed(who, &format!("{who}\r{invite}\r"));
    assert!(comes("robin", &from("wren")).ok());
    assert!(comes("mira", &from("robin")).ok());
    let shows = |who: &str| town.ssh(who, &["invites"], b"").out;
    // One who is gone counts still.
    assert!(town.ssh("robin", &["leave", "robin"], b"").ok());
    for who in ["wren", "mira"] {
        let invite = from(who);
        let done = comes("finch", &invite);
        assert!(!done.ok() && done.out.contains("can bring in nobody more: ask hi@host.test for one"), "{}", done.out);
        assert!(town.writers.giver(&invite.parse().unwrap()).is_ok(), "one that let nobody in is used up");
    }
    assert!(shows("mira").contains("none lets anyone in now"), "{}", shows("mira"));
    let done = comes("finch", &invite(&town));
    assert!(done.ok(), "{}", done.out);
    assert!(!shows("finch").contains("none lets anyone in now"));
}

#[test]
fn of_many_who_come_at_once_where_one_may_one_does() {
    let town = Town::new();
    let terms = Terms { tries: NonZeroU32::MAX, gifts: 0, names: 2, keys: 1, contact: None };
    let door = Door::new(town.writers.clone(), None, terms);
    let enters = |who: &str| {
        let invite = town.writers.invite(Some(&"wren".parse().unwrap()), &mut rand::rng()).unwrap();
        let account = Account { handle: who.parse().unwrap(), key: Town::key(who).public_key().clone() };
        door.enter(&account, &invite)
    };
    let came = std::thread::scope(|scope| {
        let all = ["robin", "mira", "lark", "crow", "finch", "swift"].map(|who| scope.spawn(move || enters(who)));
        all.map(|one| one.join().unwrap())
    });
    assert_eq!(came.iter().filter(|one| one.is_ok()).count(), 1, "{came:?}");
    assert_eq!(came.iter().filter(|one| matches!(one, Err(Shut::Grown(_)))).count(), 5, "{came:?}");
}
