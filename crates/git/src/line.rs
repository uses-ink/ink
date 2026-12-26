use exn::ResultExt;
use gix_packetline::blocking_io::encode;
use gix_packetline::decode::{PacketLineOrWantedSize, hex_prefix};
use gix_packetline::{Channel, PacketLineRef};
use tokio::io::{AsyncRead, AsyncReadExt as _};

use crate::error::{Error, Result};

/// Reads lines of the protocol, no more than so many bytes of them.
pub struct Reader<'a, R> {
    from: &'a mut R,
    left: usize,
}

impl<'a, R: AsyncRead + Unpin> Reader<'a, R> {
    pub fn new(from: &'a mut R, most: usize) -> Self {
        Self { from, left: most }
    }

    /// The next line, without the end of line it may have; `None` ends a list of them.
    pub async fn next(&mut self) -> Result<Option<Vec<u8>>> {
        let mut size = [0; 4];
        self.from.read_exact(&mut size).await.or_raise(|| Error::Gone)?;
        // Not a cause to keep: it is an error type of its own, and says no more than this.
        let size = hex_prefix(&size).map_err(|_| Error::Strange("a line without a length"))?;
        let bytes = match size {
            PacketLineOrWantedSize::Wanted(bytes) => usize::from(bytes),
            PacketLineOrWantedSize::Line(PacketLineRef::Flush) => return Ok(None),
            PacketLineOrWantedSize::Line(_) => exn::bail!(Error::Strange("a mark of a later protocol")),
        };
        self.left = self.left.checked_sub(bytes).ok_or(Error::Long)?;
        let mut line = vec![0; bytes];
        self.from.read_exact(&mut line).await.or_raise(|| Error::Gone)?;
        let text = PacketLineRef::Data(&line).as_text().ok_or(Error::Strange("a line that is no text"))?;
        Ok(Some(text.0.to_vec()))
    }
}

/// Lines to be sent at once.
#[derive(Debug, Default)]
pub struct Lines(Vec<u8>);

impl Lines {
    /// The longest line `side-band-64k` allows, and what of it says how long it is and which band it is in.
    const LONGEST: usize = 65_520;
    const HEAD: usize = 4 + 1;

    /// The longest text of a line, without the end of line that is put behind it.
    pub const TEXT: usize = 65_516 - 1;

    /// Adds a line of text. One too long for the protocol is ink's own doing, and is an error.
    pub fn text(&mut self, line: &[u8]) -> Result<()> {
        encode::text_to_write(line, &mut self.0).map(drop).or_raise(|| Error::Repo)
    }

    /// Adds what a client shows as a fatal error.
    pub fn error(&mut self, text: &str) -> Result<()> {
        encode::error_to_write(text.as_bytes(), &mut self.0).map(drop).or_raise(|| Error::Repo)
    }

    /// Ends a list.
    pub fn end(&mut self) -> Result<()> {
        encode::flush_to_write(&mut self.0).map(drop).or_raise(|| Error::Repo)
    }

    /// Puts all there is in the band for answers.
    pub fn banded(self) -> Result<Self> {
        let mut banded = Self::default();
        for piece in self.0.chunks(Self::LONGEST - Self::HEAD) {
            encode::band_to_write(Channel::Data, piece, &mut banded.0).or_raise(|| Error::Repo)?;
        }
        banded.end()?;
        Ok(banded)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{Lines, Reader};
    use crate::error::Error;

    #[tokio::test]
    async fn lines_come_out_as_they_went_in() {
        let mut lines = Lines::default();
        lines.text(b"unpack ok").unwrap();
        lines.end().unwrap();
        assert_eq!(lines.as_bytes(), b"000eunpack ok\n0000");
        let mut from = lines.as_bytes();
        let mut reader = Reader::new(&mut from, 10);
        assert_eq!(reader.next().await.unwrap(), Some(b"unpack ok".to_vec()));
        assert_eq!(reader.next().await.unwrap(), None);
        assert_eq!(*reader.next().await.unwrap_err(), Error::Gone);
        assert_eq!(*Reader::new(&mut lines.as_bytes(), 9).next().await.unwrap_err(), Error::Long);
        assert_eq!(lines.banded().unwrap().as_bytes(), b"0017\x01000eunpack ok\n00000000");
    }

    #[test]
    fn a_long_answer_goes_in_the_longest_lines_there_may_be() {
        let mut lines = Lines::default();
        (0..9).for_each(|_| lines.text(&[b'x'; 10_000]).unwrap());
        let whole = lines.as_bytes().to_vec();
        let banded = lines.banded().unwrap();
        // The first line is 0xfff0 bytes with its head of five, and the second has all the rest.
        let (first, rest) = banded.as_bytes().split_at(65_520);
        assert_eq!(first.get(..5), Some(&b"fff0\x01"[..]));
        let second = rest.strip_suffix(b"0000").unwrap();
        assert_eq!(second.get(..5), Some(format!("{:04x}\x01", second.len()).as_bytes()));
        assert_eq!([&first[5..], &second[5..]].concat(), whole);
    }

    #[test]
    fn the_longest_text_fits_and_no_longer_one_does() {
        assert!(Lines::default().text(&vec![b'x'; Lines::TEXT]).is_ok());
        assert!(Lines::default().text(&vec![b'x'; Lines::TEXT + 1]).is_err());
    }

    #[test]
    fn a_fatal_error_is_marked_as_one() {
        let mut lines = Lines::default();
        lines.error("no").unwrap();
        assert_eq!(lines.as_bytes(), b"000aERR no");
    }

    #[tokio::test]
    async fn what_is_no_line_is_refused() {
        for bytes in [&b"0001"[..], b"0003", b"0004", b"zzzz", b"-001"] {
            let read = Reader::new(&mut &*bytes, 99).next().await;
            assert!(matches!(*read.unwrap_err(), Error::Strange(_)), "{}", bytes.escape_ascii());
        }
        assert_eq!(*Reader::new(&mut &b"0009ab"[..], 99).next().await.unwrap_err(), Error::Gone);
    }
}
