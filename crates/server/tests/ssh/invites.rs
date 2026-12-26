//! An invite in whatever line it comes, and what comes after it.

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
