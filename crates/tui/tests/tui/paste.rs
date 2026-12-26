//! A paste is text, and whoever is in one that never ends can still leave.

use ink_tui::{Key, Keys};

const OPEN: &str = "\x1b[200~";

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
