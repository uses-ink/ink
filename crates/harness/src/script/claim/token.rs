use std::str::FromStr;

use model::{Either, Media};
use strum::VariantArray;

use super::Error;

/// A word of a claim: bare, a `selector` in backticks, or "text" in quotes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Word(String),
    Selector(String),
    Text(String),
}

/// How a number compares with the one a claim names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
pub enum Cmp {
    #[strum(serialize = "<")]
    Less,
    #[strum(serialize = "<=")]
    Most,
    #[strum(serialize = "=")]
    Equal,
    #[strum(serialize = ">=")]
    Least,
    #[strum(serialize = ">")]
    More,
}

/// A number with how it compares: `< 8000`, `= 3`, `>= 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bound {
    /// The comparison.
    pub cmp: Cmp,
    /// What is compared against.
    pub value: usize,
}

impl Token {
    /// Splits text into tokens; commas separate like spaces.
    ///
    /// # Errors
    /// An unclosed quote or backtick.
    pub fn split(text: &str) -> Result<Vec<Self>, Error> {
        let mut tokens = Vec::new();
        let mut chars = text.trim().chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == ',' {
                chars.next();
                continue;
            }
            if c == '`' || c == '"' {
                chars.next();
                let mut inner = String::new();
                let mut closed = false;
                for d in chars.by_ref() {
                    if d == c {
                        closed = true;
                        break;
                    }
                    inner.push(d);
                }
                if !closed {
                    return Err(Error::Unclosed { quote: c, text: text.to_owned() });
                }
                tokens.push(if c == '`' { Self::Selector(inner) } else { Self::Text(inner) });
                continue;
            }
            let mut word = String::new();
            while let Some(&d) = chars.peek() {
                if d.is_whitespace() || d == ',' || ((d == '"' || d == '`') && word == "!") {
                    break;
                }
                word.push(d);
                chars.next();
            }
            tokens.push(Self::Word(word));
        }
        Ok(tokens)
    }

    /// The word, when it is a bare one.
    pub fn word(&self) -> Option<&str> {
        match self {
            Self::Word(w) => Some(w),
            _ => None,
        }
    }

    /// Quoted texts, or `none` for no texts.
    pub fn texts(tokens: &[Self]) -> Result<Vec<String>, Error> {
        match tokens {
            [Self::Word(w)] if w == "none" => Ok(Vec::new()),
            [] => Err(Error::expected("\"quoted\" texts, or none", "nothing")),
            _ => tokens
                .iter()
                .map(|t| match t {
                    Self::Text(t) => Ok(t.clone()),
                    other => Err(Error::expected("\"quoted\" texts", other)),
                })
                .collect(),
        }
    }

    /// Bare words, joined by spaces.
    pub fn words(tokens: &[Self]) -> Result<Vec<String>, Error> {
        tokens.iter().map(|t| t.word().map(str::to_owned).ok_or_else(|| Error::expected("bare words", t))).collect()
    }

    /// A word read as a number.
    pub fn number<N: FromStr>(word: &str) -> Result<N, Error> {
        word.parse().map_err(|_| Error::expected("a number", word))
    }

    /// A word read as two numbers around `by`: `40x20`, `3-9`.
    pub fn pair<N: FromStr>(word: &str, by: char) -> Result<(N, N), Error> {
        let (a, b) = word.split_once(by).ok_or_else(|| Error::expected("two numbers", word))?;
        Ok((Self::number(a)?, Self::number(b)?))
    }

    /// A word read as a kind of file: `html`, `avif`.
    pub fn media(word: &str) -> Result<Media, Error> {
        let named = |m: &&Media| format!("{m:?}").eq_ignore_ascii_case(word);
        Media::VARIANTS.iter().find(named).copied().ok_or_else(|| Error::expected("a kind of file such as html", word))
    }
}

impl Bound {
    /// Reads `<op> <n>` or a bare `<n>` meaning equal.
    pub fn parse(tokens: &[Token]) -> Result<Self, Error> {
        let (cmp, value) = match tokens {
            [Token::Word(n)] => (Cmp::Equal, n),
            [Token::Word(sign), Token::Word(n)] => {
                (sign.parse().map_err(|_| Error::expected(Either(Cmp::VARIANTS), sign))?, n)
            }
            _ => return Err(Error::expected("a number, or a comparison and a number", tokens)),
        };
        Ok(Self { cmp, value: Token::number(value)? })
    }

    /// Whether `found` is within the bound.
    pub fn admits(self, found: usize) -> bool {
        match self.cmp {
            Cmp::Less => found < self.value,
            Cmp::Most => found <= self.value,
            Cmp::Equal => found == self.value,
            Cmp::Least => found >= self.value,
            Cmp::More => found > self.value,
        }
    }

    /// Asserts `found` is within the bound.
    ///
    /// # Panics
    /// When it is not, naming `what`.
    #[track_caller]
    pub fn check(self, what: &str, found: usize) {
        assert!(self.admits(found), "{what}: expected {} {}, found {found}", self.cmp, self.value);
    }
}
