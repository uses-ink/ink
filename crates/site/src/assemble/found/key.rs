use std::borrow::Cow;

use memchr::memmem;

mod armour;
mod kind;
#[cfg(test)]
mod steps;
#[cfg(test)]
mod tests;

/// A private key in a file: alone, beside a certificate, in the middle of a post, in base64 once more, or with something
/// stuck to its lines. Told by the mark of its format and by what follows, so that a post about keys is none.
pub struct Key;

impl Key {
    /// Without one of these a file holds no key, and no more of it is read.
    const MARKS: [&'static str; 6] =
        ["PRIVATE KEY", "PRIVATE%20KEY", "AGE-SECRET-KEY-", "PuTTY-User-Key-File-", "PrivateKey", armour::ENCODED];
    /// The letters age writes a key in, and how many of them there are at least.
    const AGE: (&'static str, usize) = ("QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L", 58);
    /// How text is written inside other text, and what it stands for.
    const WRITTEN: [(&'static str, &'static str); 14] = [
        // Five dashes, where an editor made them typographic.
        ("\u{2014}\u{2013}", "-----"),
        ("\u{2014}\u{2014}-", "-----"),
        ("\\n", " "),
        ("\\r", " "),
        ("\\u000a", " "),
        ("\\u000d", " "),
        ("\\/", "/"),
        ("\\-", "-"),
        ("%2B", "+"),
        ("%2F", "/"),
        ("%3D", "="),
        ("%0A", " "),
        ("%0D", " "),
        ("%20", " "),
    ];
    /// The key the manual of `wg` shows, which tutorials copy.
    const WG_EXAMPLE: &'static str = "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=";
    /// The shortest line of `PuTTY`'s private part, that of a DSA key.
    const PUTTY: usize = 24;
    /// How far after the number of its lines the first of them begins, whatever quote or sign is before it.
    const COUNTED: usize = 256;

    /// Whether a file holds a private key.
    #[must_use]
    pub fn held(bytes: &[u8]) -> bool {
        match Self::unicode(bytes) {
            Some(text) => Self::marked(text.as_bytes()) && Self::written(&text),
            // A picture of many MiB is looked through as it is, and not made into text first.
            None => Self::marked(bytes) && Self::written(&String::from_utf8_lossy(bytes)),
        }
    }

    /// The text of a file in UTF-16, with its mark or without: what the `>` of `PowerShell` writes.
    fn unicode(bytes: &[u8]) -> Option<String> {
        let (order, mark): (fn([u8; 2]) -> u16, usize) = match bytes {
            [0xff, 0xfe, ..] => (u16::from_le_bytes, 1),
            [0xfe, 0xff, ..] => (u16::from_be_bytes, 1),
            [one, 0, two, 0, ..] if *one != 0 && *two != 0 => (u16::from_le_bytes, 0),
            [0, one, 0, two, ..] if *one != 0 && *two != 0 => (u16::from_be_bytes, 0),
            _ => return None,
        };
        let units = bytes.as_chunks::<2>().0.iter().skip(mark).copied().map(order);
        Some(char::decode_utf16(units).map(|letter| letter.unwrap_or(char::REPLACEMENT_CHARACTER)).collect())
    }

    fn marked(bytes: &[u8]) -> bool {
        Self::MARKS.iter().any(|mark| memmem::find(bytes, mark.as_bytes()).is_some())
    }

    /// Whether one of the marks has a key after it.
    fn written(text: &str) -> bool {
        let text = Self::plain(text);
        Self::armoured(&text)
            || Self::encoded(&text)
            || Self::age(&text)
            || Self::putty(&text)
            || Self::wireguard(&text)
    }

    /// It with what stands for a letter or the end of a line taken for that.
    fn plain(text: &str) -> Cow<'_, str> {
        Self::WRITTEN.iter().fold(Cow::Borrowed(text), |text, (from, to)| {
            if text.contains(from) { text.replace(from, to).into() } else { text }
        })
    }

    /// The identity of age, and the one that stands against quantum computers.
    fn age(text: &str) -> bool {
        let (letters, least) = Self::AGE;
        text.split("AGE-SECRET-KEY-").skip(1).any(|rest| {
            let rest = rest.strip_prefix("PQ-").unwrap_or(rest);
            rest.strip_prefix('1')
                .is_some_and(|key| key.chars().take_while(|it| letters.contains(*it)).count() >= least)
        })
    }

    /// `PuTTY`'s own file, whose private lines say how many follow: the first long run after that number, whatever
    /// quote or sign is before it.
    fn putty(text: &str) -> bool {
        text.contains("PuTTY-User-Key-File-")
            && text.split("Private-Lines:").skip(1).any(|rest| {
                let rest = rest.get(..rest.floor_char_boundary(Self::COUNTED)).unwrap_or(rest);
                let mut runs = rest.split(|letter| !Self::letter(letter));
                runs.any(|run| run.len() >= Self::PUTTY)
            })
    }

    /// The `PrivateKey =` of a `WireGuard` interface: 32 bytes in base64.
    fn wireguard(text: &str) -> bool {
        text.split("PrivateKey").skip(1).any(|rest| {
            let Some(value) = rest.trim_start_matches([' ', '\t']).strip_prefix('=') else { return false };
            let value = value.trim_start_matches([' ', '\t', '"', '\'']);
            let key: String = value.chars().take_while(|letter| Self::letter(*letter)).collect();
            let varied = key.chars().collect::<std::collections::BTreeSet<_>>().len() >= 16;
            key.len() == 44 && key.ends_with('=') && varied && key != Self::WG_EXAMPLE
        })
    }

    fn letter(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || "+/=".contains(letter)
    }
}
