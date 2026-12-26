//! Every way a key was tried, and every post about keys: each is made here, from bytes that are drawn by chance behind the
//! first bytes of its kind, so that no key of anybody's is written down.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::{Key, steps};

mod held;
mod kinds;
mod published;

/// Each file by the name it was tried under.
type Files = Vec<(&'static str, Vec<u8>)>;

/// Bytes that begin so and go on as chance draws them from `seed`.
fn shaped(begins: &[u8], many: usize, seed: u64) -> Vec<u8> {
    let step = |state: &u64| Some(state.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f));
    let drawn = std::iter::successors(step(&seed), step).map(|state| state.to_le_bytes()[5]);
    begins.iter().copied().chain(drawn).take(many).collect()
}

/// Them in base64, `wide` letters to a line.
fn lines(bytes: &[u8], wide: usize) -> String {
    let letters: Vec<char> = STANDARD.encode(bytes).chars().collect();
    let lines: Vec<String> = letters.chunks(wide).map(|line| line.iter().collect()).collect();
    lines.join("\n")
}

fn pem(label: &str, body: &str) -> String {
    let dashes = "-".repeat(5);
    format!("{dashes}BEGIN {label}{dashes}\n{body}\n{dashes}END {label}{dashes}\n")
}

/// Each line of a text as `write` puts it, in a block of code.
fn fenced(text: &str, write: impl Fn(&str) -> String) -> String {
    format!("```\n{}```\n", text.lines().map(write).collect::<String>())
}

/// The names of those that are not as `held` says.
fn wrong(files: &Files, held: bool) -> Vec<&str> {
    files.iter().filter(|(_, bytes)| Key::held(bytes) != held).map(|(name, _)| *name).collect()
}

#[test]
fn every_private_key_is_held_however_it_is_written() {
    assert_eq!(wrong(&held::files(), true), Vec::<&str>::new());
}

#[test]
fn what_only_speaks_of_keys_is_published() {
    assert_eq!(wrong(&published::files(), false), Vec::<&str>::new());
}

/// However often a mark or a run of dashes stands in a file, it is looked through once: the work grows with the file.
#[test]
fn a_file_is_looked_through_once_whatever_is_in_it() {
    let begin = "-----BEGIN PRIVATE KEY-----";
    let units = [
        format!("{begin}\n"),
        format!("{begin} and so on "),
        format!("{begin}x{}", "-".repeat(16_300)),
        format!("{begin}x{}", "---- ".repeat(3200)),
        format!("{begin}x{}", format!("----{}", " ".repeat(60)).repeat(250)),
        "-----BEGIN PRIVATE KEY----PRIVATE KEY----PRIVATE KEY----x ".to_owned(),
        "LS0tLS1CRUdJTi ".to_owned(),
        "LS0tLS1CRUdJTiLS0tLS1CRUdJTi".to_owned(),
    ];
    for unit in units {
        let text = unit.repeat((1 << 20) / unit.len() + 1);
        let taken = steps::of(|| {
            let _ = Key::held(text.as_bytes());
        });
        assert!(taken <= 4 * text.len(), "{taken} steps for {} bytes of {}", text.len(), &unit[..40.min(unit.len())]);
    }
}
