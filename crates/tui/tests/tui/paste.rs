//! A paste is text wherever a slow line cuts it, and whoever is in one that never ends can still leave.

use ink_tui::{Did, Key, Keys};

use crate::seat::Seat;

const OPEN: &str = "\x1b[200~";
const CLOSE: &str = "\x1b[201~";

/// The keys in these bytes, cut there, with no time between the parts; and `q` pressed after them.
fn cut(sent: &[u8], first: usize, second: usize) -> Vec<Key> {
    let mut keys = Keys::default();
    let parts = [&sent[..first], &sent[first..second], &sent[second..]];
    let seen = parts.iter().flat_map(|part| keys.read(part)).collect();
    assert_eq!(keys.read(b"q"), [Key::Char('q')], "cut at {first} and {second}: {}", sent.escape_ascii());
    seen
}

#[test]
fn whoever_is_in_a_paste_that_never_ends_can_leave() {
    let mut keys = Keys::default();
    keys.read(format!("{OPEN}dy").as_bytes());
    assert_eq!([keys.read(b"q"), keys.read(b"\x04")].concat(), [], "a paste is text still");
    assert_eq!(keys.read(b"\x03"), [Key::Stop]);
    assert_eq!(keys.read(b"q"), [Key::Char('q')]);
    // Among other bytes it is a letter of what is pasted.
    keys.read(format!("{OPEN}d").as_bytes());
    assert_eq!(keys.read(b"a\x03b"), []);
}

#[test]
fn no_byte_of_a_paste_is_a_key_wherever_it_is_cut() {
    let texts = [
        "dy",
        "",
        // Not ctrl-c: sent by itself it ends a paste.
        "q\r\nq\x04",
        "\x1b",
        "\x1b[Aq\x1b[<0;12;1M",
        "a\0b\x07\x1b]52;c;x\x1b\\",
        "\u{e9}\u{65e5}\u{1f6b2}",
        "x\x1b[200~y",
        "x\x1b[201y\x1b[20",
    ];
    for text in texts {
        let sent = format!("{OPEN}{text}{CLOSE}");
        let whole = cut(sent.as_bytes(), 0, 0);
        assert!(whole.iter().all(|key| matches!(key, Key::Pasted(_))), "{whole:?}");
        for first in 0..=sent.len() {
            for second in first..=sent.len() {
                assert_eq!(cut(sent.as_bytes(), first, second), whole, "{text:?} cut at {first} and {second}");
            }
        }
    }
}

#[test]
fn an_escape_alone_is_a_key_once_time_has_passed_and_a_paste_after_it_is_none() {
    let mut keys = Keys::default();
    assert_eq!(keys.read(b"\x1b"), []);
    assert_eq!(keys.passed(), [Key::Escape]);
    keys.read(b"\x1b");
    // No time between the two: both are read for what they are.
    let seen = keys.read(format!("{OPEN}dy{CLOSE}q").as_bytes());
    assert_eq!(seen, [Key::Escape, Key::Pasted('d'), Key::Pasted('y'), Key::Char('q')]);
}

#[test]
fn a_letter_soon_after_an_escape_is_a_letter() {
    let mut keys = Keys::default();
    keys.read(b"\x1b");
    assert_eq!(keys.read(b"n"), [Key::Escape, Key::Char('n')]);
}

#[test]
fn an_escape_right_before_another_key_types_none_of_its_letters() {
    for (next, key) in [("\x1b[A", Key::Up), ("\x1b[5~", Key::PageUp), ("\x1b[3~", Key::Delete)] {
        let mut keys = Keys::default();
        assert_eq!(keys.read(format!("\x1b{next}").as_bytes()), [Key::Escape, key], "{}", next.escape_debug());
    }
    let mouse = Keys::default().read(b"\x1b\x1b[<0;3;2M");
    assert_eq!(mouse, [Key::Escape, Key::Click(2, 1)]);
}

#[test]
fn what_is_pasted_holds_no_more_than_an_answer_has() {
    let mut keys = Keys::default();
    let long = "\u{65e5}".repeat(1 << 16);
    let seen = keys.read(format!("{OPEN}{long}{CLOSE}").as_bytes());
    assert!(seen.len() <= 1600 && seen.iter().all(|key| matches!(key, Key::Pasted(_))), "{}", seen.len());
}

#[test]
fn what_is_pasted_into_find_is_looked_for_once() {
    let mut seat = Seat::new((80, 16));
    seat.tui.go(1, Seat::files(&["a"]));
    seat.tui.find();
    let keys = Keys::default().read(format!("{OPEN}notes/a{CLOSE}").as_bytes());
    let all = keys.iter().enumerate().map(|(nth, key)| seat.tui.press_before(*key, keys.get(nth + 1).copied()));
    let came: Vec<Did> = all.filter(|did| *did != Did::Nothing).collect();
    assert_eq!(came, [Did::Find("notes/a".to_owned())]);
}
