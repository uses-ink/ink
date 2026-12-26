use std::fmt;
use std::str::FromStr;

use model::Hash;
use rand::CryptoRng;
use rand::seq::IndexedRandom as _;

/// The user name a new device signs in with, once, to become one of a writer's computers: `7k2mp-9xqdr`. Whoever has it
/// gets in as that writer, so it is made at random out of 350 million million, and nothing writes it down.
#[derive(Clone, PartialEq, Eq)]
pub struct Pass(String);

/// The text is no such word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a one-time word")]
pub struct PassError;

impl Pass {
    /// Crockford's base 32, which leaves out the letters that pass for digits or for each other.
    const LETTERS: &'static [u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";
    const LONG: usize = 10;
    const HALF: usize = Self::LONG / 2;

    /// A new one. It begins with a digit, as no login name does, which ssh would send by itself.
    pub fn random(random: &mut impl CryptoRng) -> Self {
        let (digits, _) = Self::LETTERS.split_at(10);
        let first = digits.choose(random).into_iter();
        let rest = (1..Self::LONG).filter_map(|_| Self::LETTERS.choose(random));
        let word = first.chain(rest).map(|&letter| char::from(letter)).collect();
        Self(word)
    }

    /// What it is known by where it is kept.
    #[must_use]
    pub fn hash(&self) -> Hash {
        Hash::of(self.0.as_bytes())
    }

    /// As its writer is told it, in two halves.
    #[must_use]
    pub fn shown(&self) -> String {
        let (first, second) = self.0.split_at(Self::HALF);
        format!("{first}-{second}")
    }
}

impl FromStr for Pass {
    type Err = PassError;

    /// However it was typed: in capitals, without the dash, or with a letter for the digit it looks like.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let word: String = text
            .chars()
            .filter(|&c| c != '-')
            .map(|c| match c.to_ascii_lowercase() {
                'o' => '0',
                'i' | 'l' => '1',
                c => c,
            })
            .collect();
        let known = word.bytes().all(|byte| Self::LETTERS.contains(&byte));
        let digit = word.starts_with(|c: char| c.is_ascii_digit());
        if known && digit && word.len() == Self::LONG { Ok(Self(word)) } else { Err(PassError) }
    }
}

/// It is a secret: not even a log for bugs has it.
impl fmt::Debug for Pass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pass(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::Pass;

    #[test]
    fn a_word_reads_back_however_it_is_typed_and_no_login_name_is_one() {
        for _ in 0..200 {
            let pass = Pass::random(&mut rand::rng());
            let shown = pass.shown();
            assert!(
                shown.starts_with(|c: char| c.is_ascii_digit()) && !shown.contains(['i', 'l', 'o', 'u']),
                "{shown}"
            );
            for typed in [shown.clone(), shown.to_uppercase(), shown.replace('-', "")] {
                assert_eq!(typed.parse(), Ok(pass.clone()));
            }
        }
        assert_eq!("7K2MP-9XQOl".parse::<Pass>(), "7k2mp9xq01".parse());
        // Login names people have, and words that are nearly one.
        for name in ["root", "admin", "join", "git", "james-brown", "u0_a1234567", "7k2mp-9xqd", "7k2mp-9xqdu", ""] {
            assert!(name.parse::<Pass>().is_err(), "{name}");
        }
        assert_eq!(format!("{:?}", Pass::random(&mut rand::rng())), "Pass(..)");
    }
}
