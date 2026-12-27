//! The letters of a text in an encoding that nobody names, with those that are written another way.

use percent_encoding::percent_decode_str;
use quick_xml::escape::resolve_html5_entity;

pub struct Letters {
    /// The text in each way it may be meant.
    pub forms: Vec<String>,
    /// Whether its encoding is known; else its letters beyond ASCII may be others.
    pub sure: bool,
}

impl Letters {
    /// The longest name of a character in HTML has 31 letters, and a `;` ends it.
    const ENTITY: usize = 32;

    pub fn of(bytes: &[u8]) -> Self {
        let (texts, sure) = Self::read(bytes);
        let mut forms = Vec::new();
        for text in texts {
            // In UTF-32 each letter of ASCII still has empty ones beside it.
            let text = text.replace('\0', "");
            let undone = Self::undone(&text);
            // An address is read as if these were not in it.
            for undone in [undone.replace(['\t', '\n', '\r'], ""), undone.clone()] {
                let led = percent_decode_str(&undone);
                match led.clone().decode_utf8() {
                    Ok(led) => forms.push(led.into_owned()),
                    Err(_) => {
                        forms.extend([led.clone().decode_utf8_lossy().into_owned(), led.map(char::from).collect()]);
                    }
                }
            }
            forms.extend([undone, text]);
        }
        forms.dedup();
        Self { forms, sure }
    }

    fn read(bytes: &[u8]) -> (Vec<String>, bool) {
        let wide = |bytes: &[u8], pair: fn([u8; 2]) -> u16| {
            let units: Vec<u16> = bytes.as_chunks().0.iter().map(|two| pair(*two)).collect();
            String::from_utf16_lossy(&units)
        };
        match bytes {
            [0xFF, 0xFE, rest @ ..] => (vec![wide(rest, u16::from_le_bytes)], true),
            [0xFE, 0xFF, rest @ ..] => (vec![wide(rest, u16::from_be_bytes)], true),
            _ if bytes.contains(&0) => {
                let plain: Vec<u8> = bytes.iter().copied().filter(|byte| *byte != 0).collect();
                let (mut texts, _) = Self::read(&plain);
                texts.extend([wide(bytes, u16::from_le_bytes), wide(bytes, u16::from_be_bytes)]);
                (texts, false)
            }
            _ => match std::str::from_utf8(bytes) {
                Ok(text) => (vec![text.to_owned()], true),
                // Of the encodings of one byte a letter this is the one there is most of.
                Err(_) => (vec![bytes.iter().copied().map(char::from).collect()], false),
            },
        }
    }

    /// The text with each character that HTML, YAML or markdown has another way to write as itself.
    fn undone(text: &str) -> String {
        let (mut undone, mut rest) = (String::with_capacity(text.len()), text);
        while let Some(at) = rest.find(['&', '\\']) {
            let (before, from) = rest.split_at(at);
            undone.push_str(before);
            let (written, length) = Self::escape(from).unwrap_or_else(|| (from.chars().take(1).collect(), 1));
            undone.push_str(&written);
            rest = from.get(length..).unwrap_or_default();
        }
        undone + rest
    }

    /// What `text` starts with another way to write, and how long that is.
    fn escape(text: &str) -> Option<(String, usize)> {
        if let Some(number) = text.strip_prefix("&#") {
            let (digits, radix) = number.strip_prefix(['x', 'X']).map_or((number, 10), |digits| (digits, 16));
            let end = digits.find(|digit: char| !digit.is_digit(radix)).unwrap_or(digits.len());
            let code = u32::from_str_radix(digits.get(..end)?, radix).ok()?;
            let closed = usize::from(digits.get(end..)?.starts_with(';'));
            return Some((char::from_u32(code)?.into(), text.len() - digits.len() + end + closed));
        }
        if let Some(name) = text.strip_prefix('&') {
            let end = name.bytes().take(Self::ENTITY).position(|byte| !byte.is_ascii_alphanumeric())?;
            // A browser takes some of them without the `;`.
            let closed = usize::from(name.get(end..)?.starts_with(';'));
            return Some((resolve_html5_entity(name.get(..end)?)?.to_owned(), 1 + end + closed));
        }
        let kind = text.strip_prefix('\\')?.chars().next()?;
        let digits = match kind {
            'x' => 2,
            'u' => 4,
            'U' => 8,
            mark => return mark.is_ascii_punctuation().then(|| (mark.into(), 2)),
        };
        let code = u32::from_str_radix(text.get(2..2 + digits)?, 16).ok()?;
        Some((char::from_u32(code)?.into(), 2 + digits))
    }
}
