//! PEM as ssh, openssl and gpg write it, the like of it that SSH2 has with four dashes, and either in base64 once more.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use memchr::memmem;

use super::{Key, kind};

/// `-----BEGIN` in base64.
pub const ENCODED: &str = "LS0tLS1CRUdJTi";
/// How far after its first line a key is looked for: headers are before it.
const NEAR: usize = 16 << 10;
/// More than any `BEGIN` line has before the words that end its label.
const LABEL: usize = 64;
/// The least letters of all that is between the two lines of a whole key.
const WHOLE: usize = 40;
/// The least of a line of a whole key that is not its last: words are shorter.
const WRAP: usize = 16;
/// The least of a run that is the short last line of a key.
const LAST: usize = 20;

/// What stands after the first line of an armoured key.
struct Armoured<'a> {
    /// Up to the next first or last line.
    body: &'a str,
    /// Whether the last line is there.
    ended: bool,
    /// Whether its label says `OpenPGP`.
    pgp: bool,
}

impl Key {
    /// Whether a `BEGIN` line of a private key has one after it.
    pub(super) fn armoured(text: &str) -> bool {
        text.match_indices("PRIVATE KEY").any(|(at, label)| {
            let (Some(before), Some(after)) = (text.get(..at), text.get(at + label.len()..)) else { return false };
            // No further back than a label is long: a file of one line is read once, and not once for each mention.
            let near = before.floor_char_boundary(before.len().saturating_sub(LABEL));
            let line = before.get(near..).and_then(|near| near.split(['\n', '\r']).next_back()).unwrap_or_default();
            let after = after.strip_prefix(" BLOCK").unwrap_or(after).trim_start_matches(' ');
            let begins = line.contains("----BEGIN ") || line.contains("---- BEGIN ");
            let Some(body) = after.strip_prefix("----").filter(|_| begins) else { return false };
            let body = body.trim_start_matches('-');
            let body = body.get(..body.floor_char_boundary(NEAR)).unwrap_or(body);
            let (end, ended) = Self::end(body);
            let key = Armoured { body: body.get(..end).unwrap_or(body), ended, pgp: line.contains("PGP") };
            #[cfg(test)]
            super::steps::take(key.body.len());
            key.whole() || key.begun()
        })
    }

    /// Where the next first or last line of an armoured thing begins, which is as far as a key goes, and whether that is
    /// a last line.
    fn end(body: &str) -> (usize, bool) {
        let mut from = 0;
        while let Some(found) = body.get(from..).and_then(|rest| memmem::find(rest.as_bytes(), b"----")) {
            let at = from + found;
            let rest = body.get(at..).unwrap_or_default();
            // A run of dashes and blanks is stepped over once, however long it is.
            let word = rest.trim_start_matches(['-', ' ']);
            if word.starts_with("END") || word.starts_with("BEGIN") {
                return (at, word.starts_with("END"));
            }
            from = at + (rest.len() - word.len()).max(4);
            #[cfg(test)]
            super::steps::take(rest.len() - word.len());
        }
        (body.len(), false)
    }

    /// Whether a PEM that is written in base64 once more, as a Kubernetes secret has it, is that of a private key.
    pub(super) fn encoded(text: &str) -> bool {
        let mut done = 0;
        text.match_indices(ENCODED).any(|(at, _)| {
            if at < done {
                return false;
            }
            let rest = text.get(at..).unwrap_or_default();
            // Lines it was folded into, and what sets them in, are no part of it.
            let letters = rest.char_indices().filter(|(_, letter)| !letter.is_ascii_whitespace());
            let letters = letters.take_while(|(_, letter)| Self::letter(*letter) && *letter != '=').take(NEAR);
            let mut run = String::new();
            for (offset, letter) in letters {
                run.push(letter);
                done = at + offset + 1;
            }
            #[cfg(test)]
            super::steps::take(run.len());
            run.truncate(run.len() / 4 * 4);
            let bytes = STANDARD_NO_PAD.decode(run).unwrap_or_default();
            Self::armoured(&Self::plain(&String::from_utf8_lossy(&bytes)))
        })
    }
}

impl Armoured<'_> {
    /// Whether both lines are there and all between them, headers aside, is base64: a key of any kind.
    fn whole(&self) -> bool {
        if !self.ended {
            return false;
        }
        let lines = self.body.split(['\n', '\r']).map(str::trim);
        // A header has a colon, and the sum at the end of OpenPGP starts with `=`.
        let lines = lines.filter(|line| !line.contains(':') && !line.starts_with('='));
        let parts: Vec<&str> = lines.flat_map(str::split_ascii_whitespace).collect();
        let Some((_, full)) = parts.split_last() else { return false };
        let joined = parts.concat();
        let letters = joined.trim_end_matches('=');
        full.iter().all(|part| part.len() >= WRAP)
            && letters.len() >= WHOLE
            && letters.contains(|letter: char| letter.is_ascii_uppercase())
            && letters.contains(|letter: char| letter.is_ascii_lowercase())
            && STANDARD_NO_PAD.decode(letters).is_ok()
    }

    /// Whether it begins as a key of a known kind does and goes on for long enough: its runs of base64 letters are read
    /// through whatever is stuck to them.
    fn begun(&self) -> bool {
        // A key under a passphrase of the old kind is noise from its first letter on, and says so above.
        let sealed = self.body.contains("Proc-Type:") && self.body.contains("ENCRYPTED");
        let base64 = |letter: char| letter.is_ascii_alphanumeric() || "+/".contains(letter);
        let mut runs = self.body.split(move |letter| !base64(letter));
        let Some(mut left) = runs.by_ref().find_map(|run| self.opening(run, sealed)) else { return false };
        // The lines that go on, and the short one that may end them: none of what may stand between is as long.
        let mut last = 0;
        for run in runs {
            if left == 0 {
                break;
            }
            if run.len() >= kind::LINE {
                left = left.saturating_sub(run.len());
            } else if run.len() >= LAST {
                last = run.len();
            }
        }
        left <= last
    }

    /// Whether a key begins in this run, and how many letters of it have to come after the run.
    fn opening(&self, run: &str, sealed: bool) -> Option<usize> {
        // A few letters may be stuck in front, as the `+` of a diff is.
        let need = (0..=4).find_map(|stuck| {
            let from = run.get(stuck..)?;
            let head = STANDARD_NO_PAD.decode(from.get(..kind::HEAD)?).ok()?;
            Some((kind::least(&head, self.pgp)?, from.len()))
        });
        let drawn = || {
            let mixed = run.contains(|letter: char| letter.is_ascii_uppercase())
                && run.contains(|letter: char| letter.is_ascii_lowercase());
            (sealed && mixed && run.len() >= kind::LINE).then_some((kind::MOST, run.len()))
        };
        need.or_else(drawn).map(|(need, here)| need.saturating_sub(here))
    }
}
