use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation as _;

/// A place in a text, moved forward only.
#[derive(Clone, Copy)]
pub struct Cursor<'a> {
    text: &'a str,
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    pub const fn new(text: &'a str) -> Self {
        Self { text, rest: text }
    }

    /// The bytes of the letter ahead; none at the end.
    pub fn next(&self) -> Range<usize> {
        self.place()..self.place() + self.letter().map_or(0, char::len_utf8)
    }

    /// The bytes of the letter behind.
    pub fn last(&self) -> Range<usize> {
        let letter = self.since(0).chars().next_back();
        self.place() - letter.map_or(0, char::len_utf8)..self.place()
    }

    /// How many bytes are behind it.
    pub const fn place(&self) -> usize {
        self.text.len() - self.rest.len()
    }

    /// What is ahead.
    pub const fn rest(&self) -> &'a str {
        self.rest
    }

    /// What was read since a byte.
    pub fn since(&self, from: usize) -> &'a str {
        self.text.get(from..self.place()).unwrap_or_default()
    }

    pub fn byte(&self) -> Option<u8> {
        self.rest.as_bytes().first().copied()
    }

    /// The byte after the next.
    pub fn second(&self) -> Option<u8> {
        self.rest.as_bytes().get(1).copied()
    }

    pub fn letter(&self) -> Option<char> {
        self.rest.chars().next()
    }

    /// Moves past `bytes`, and gives them; none when that is inside a letter or past the end.
    pub fn take(&mut self, bytes: usize) -> &'a str {
        let Some((taken, rest)) = self.rest.split_at_checked(bytes) else { return "" };
        self.rest = rest;
        taken
    }

    pub fn eat(&mut self, text: &str) -> bool {
        let rest = self.rest.strip_prefix(text);
        self.rest = rest.unwrap_or(self.rest);
        rest.is_some()
    }

    /// Moves past every letter that is `like` this.
    pub fn run(&mut self, like: impl Fn(char) -> bool) -> &'a str {
        self.take(self.rest.find(|letter| !like(letter)).unwrap_or(self.rest.len()))
    }

    /// Moves past spaces and what `comment` finds, which is how long a comment is that starts here, or nothing.
    #[inline]
    pub fn blank(&mut self, comment: impl Fn(&str) -> usize) {
        while let Some(byte) = self.byte()
            && byte <= b'/'
        {
            let length = if matches!(byte, b' ' | b'\n' | b'\t' | b'\r') { 1 } else { comment(self.rest) };
            if length == 0 {
                return;
            }
            self.take(length);
        }
    }

    /// How long the number is that starts here; a dot is part of it only before a digit.
    pub fn number(self) -> usize {
        let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
        let whole = digits(self.rest);
        let decimals = self.rest.get(whole..).and_then(|rest| rest.strip_prefix('.')).map_or(0, digits);
        if decimals > 0 { whole + 1 + decimals } else { whole }
    }

    /// How long the name is that starts here: letters, their marks and digits.
    pub fn word(&self) -> usize {
        let plain = self.rest.bytes().position(|byte| !byte.is_ascii_alphanumeric()).unwrap_or(self.rest.len());
        if self.rest.as_bytes().get(plain).is_none_or(u8::is_ascii) {
            return plain;
        }
        let named = |letter: char| letter != '_' && unicode_ident::is_xid_continue(letter);
        self.rest.find(|letter| !named(letter)).unwrap_or(self.rest.len())
    }

    /// The next letter with the marks that belong to it.
    pub fn cluster(&mut self) -> &'a str {
        let plain = self.byte().is_some_and(|byte| byte.is_ascii()) && self.second().is_none_or(|byte| byte.is_ascii());
        let bytes = if plain { 1 } else { self.rest.graphemes(true).next().map_or(0, str::len) };
        self.take(bytes)
    }
}
