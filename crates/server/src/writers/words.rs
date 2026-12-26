use std::collections::BTreeSet;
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
    /// The most of one line that are tried.
    const MOST: usize = 4;

    /// Those a line may hold: first what is written with dashes, as ink writes one, then any four words in a row that are
    /// out of the lists an invite is made from. Other words are a sentence.
    pub fn all_in(line: &str) -> impl Iterator<Item = Self> {
        let runs = || line.split(|c: char| !(c.is_alphabetic() || c == '-' || c.is_whitespace()));
        let dashed = runs().flat_map(str::split_whitespace).filter_map(|word| word.parse::<Self>().ok());
        let mut found: Vec<Self> = dashed.collect();
        let lists = Petnames::medium();
        for run in runs() {
            let words = run.split(|c: char| c == '-' || c.is_whitespace()).filter(|word| !word.is_empty());
            let words: Vec<&str> = words.collect();
            let four = words.windows(4).filter_map(|four| four.join(Self::BETWEEN).parse::<Self>().ok());
            found.extend(four.filter(|invite| invite.made_of(&lists)));
        }
        let mut seen = BTreeSet::new();
        found.into_iter().filter(move |invite| seen.insert(invite.clone())).take(Self::MOST)
    }

    /// Whether a line holds four words with blanks of which all but one, at least, are from the list of their place: an
    /// invite with a word wrong, which lets nobody in and so is no try at one.
    pub fn nearly_in(line: &str) -> bool {
        let lists = Petnames::medium();
        line.split(|c: char| !(c.is_alphabetic() || c.is_whitespace())).any(|run| {
            let words: Vec<&str> = run.split_whitespace().collect();
            words.windows(4).any(|four| {
                let invite = four.join(Self::BETWEEN).parse::<Self>();
                invite.is_ok_and(|invite| invite.listed(&lists) >= 3)
            })
        })
    }

    /// Whether each word is from the list its place in an invite is filled from.
    fn made_of(&self, lists: &Petnames<'_>) -> bool {
        self.listed(lists) == 4
    }

    /// How many of its words are.
    fn listed(&self, lists: &Petnames<'_>) -> usize {
        let places = [&lists.adverbs, &lists.adverbs, &lists.adjectives, &lists.nouns];
        self.0.split(Self::BETWEEN).zip(places).filter(|(word, list)| list.contains(word)).count()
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
            assert_eq!(Invite::all_in(&line).collect::<Vec<_>>(), std::slice::from_ref(&one), "{line}");
        }
        let both = format!("{one} {other}");
        assert_eq!(Invite::all_in(&both).collect::<Vec<_>>(), [one, other], "{both}");
        for line in ["invite:", "two-words", "see you there soon my friend"] {
            assert_eq!(Invite::all_in(line).next(), None, "{line}");
        }
        for text in ["", "one", "one-two", "a-b-c", "a-b-c-d-e", "../a-b-c-d", "a-b-c-d1", "a-b-c-\u{e9}"] {
            assert!(text.parse::<Invite>().is_err(), "{text}");
        }
    }
}
