use std::borrow::Cow;
use std::str::Utf8Error;
use std::sync::Arc;

use model::Hash;

/// One file's bytes and their hash.
#[derive(Debug, Clone)]
pub struct Blob {
    /// The bytes as sent.
    pub bytes: Arc<[u8]>,
    /// Their hash.
    pub hash: Hash,
}

impl Blob {
    /// The text ink reads and draws its notes on: past the byte order mark an editor left, and with a line feed for each
    /// carriage return that ends a line alone, as markdown takes such a line for one and settings do not.
    ///
    /// # Errors
    /// When it is not UTF-8.
    pub fn text(&self) -> Result<Cow<'_, str>, Utf8Error> {
        // More than one mark when a tool put its own before that of another.
        let text = std::str::from_utf8(&self.bytes)?.trim_start_matches('\u{feff}');
        let alone = |at: usize| text.as_bytes().get(at + 1).is_none_or(|next| *next != b'\n');
        if !text.match_indices('\r').any(|(at, _)| alone(at)) {
            return Ok(text.into());
        }
        let ended = text.char_indices().map(|(at, letter)| if letter == '\r' && alone(at) { '\n' } else { letter });
        Ok(ended.collect())
    }
}

impl From<Vec<u8>> for Blob {
    fn from(bytes: Vec<u8>) -> Self {
        Self { hash: Hash::of(&bytes), bytes: bytes.into() }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::Blob;

    #[test]
    fn a_text_begins_after_its_mark_and_each_line_ends_in_a_line_feed() {
        let blob = Blob::from("\u{feff}a\r\rb\r\nc\r".as_bytes().to_vec());
        assert_eq!(blob.text().unwrap(), "a\n\nb\r\nc\n");
        assert_eq!(Blob::from("\u{feff}\u{feff}---\n".as_bytes().to_vec()).text().unwrap(), "---\n");
        assert!(matches!(Blob::from(b"a\r\nb".to_vec()).text(), Ok(Cow::Borrowed(_))));
        assert!(Blob::from(vec![0xff]).text().is_err());
    }
}
