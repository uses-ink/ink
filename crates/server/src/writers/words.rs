use std::fmt;
use std::str::FromStr;

use petname::Petnames;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use ssh_key::rand_core::CryptoRng;

/// The words that let someone in, once: `oddly-calmly-tidy-otter`. Whoever has one may sign up, so it is made at random
/// out of three million million.
pub type Invite = Words<4>;

/// The words by which a writer knows their other computer: `tidy-otter`. No secret, since only that writer can use them.
pub type Code = Words<2>;

/// This many words that name something and are easy to say, made at random.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, SerializeDisplay, DeserializeFromStr)]
pub struct Words<const N: u8>(String);

/// The text is no such words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} words with dashes between them")]
pub struct WordsError(u8);

impl<const N: u8> Words<N> {
    const BETWEEN: &'static str = "-";

    /// New ones.
    pub fn random(random: &mut impl CryptoRng) -> Option<Self> {
        let words = Petnames::medium();
        let namer = words.namer(N, Self::BETWEEN);
        // Bound to a name, or it would outlive what it reads from.
        let made = namer.iter(random).next()?;
        made.parse().ok()
    }
}

impl Invite {
    /// The one invite in a line, whatever was copied along with it; none when there is none, or more than one.
    #[must_use]
    pub fn within(line: &str) -> Option<Self> {
        let mut found = Self::all_in(line);
        found.next().filter(|_| found.next().is_none())
    }

    /// Those in a line: the ones written with dashes, as ink writes one, or failing any, those typed with spaces.
    pub fn all_in(line: &str) -> impl Iterator<Item = Self> {
        let of = move |keep: fn(char) -> bool| {
            line.split(move |c| !keep(c)).filter_map(|run| run.parse::<Self>().ok()).peekable()
        };
        let mut dashed = of(|c| c.is_alphabetic() || c == '-');
        let spaced = dashed.peek().is_none().then(|| of(|c| c.is_alphabetic() || c == '-' || c == ' '));
        dashed.chain(spaced.into_iter().flatten())
    }
}

impl<const N: u8> FromStr for Words<N> {
    type Err = WordsError;

    /// However they were typed: in capitals, or with spaces.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let words: Vec<_> = text.split([' ', '-']).filter(|word| !word.is_empty()).map(str::to_lowercase).collect();
        let plain = words.iter().all(|word| word.bytes().all(|byte| byte.is_ascii_lowercase()));
        if plain && words.len() == usize::from(N) { Ok(Self(words.join(Self::BETWEEN))) } else { Err(WordsError(N)) }
    }
}

impl<const N: u8> fmt::Display for Words<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Invite;

    #[test]
    fn an_invite_reads_back_however_it_is_typed() {
        for _ in 0..50 {
            let invite = Invite::random(&mut rand::rng()).unwrap();
            assert_eq!(invite.to_string().parse(), Ok(invite.clone()));
            assert_eq!(invite.to_string().to_uppercase().replace('-', " ").parse(), Ok(invite));
        }
        let [one, other] = std::array::from_fn(|_| Invite::random(&mut rand::rng()).unwrap());
        for line in [format!("Invite: {one}."), format!("\u{201c}{one}\u{201d} "), one.to_string().replace('-', " ")] {
            assert_eq!(Invite::within(&line), Some(one.clone()), "{line}");
        }
        for line in [format!("{one} {other}"), "invite:".to_owned(), "two-words".to_owned()] {
            assert_eq!(Invite::within(&line), None, "{line}");
        }
        for text in ["", "one", "one-two", "a-b-c", "a-b-c-d-e", "../a-b-c-d", "a-b-c-d1", "a-b-c-\u{e9}"] {
            assert!(text.parse::<Invite>().is_err(), "{text}");
        }
    }
}
