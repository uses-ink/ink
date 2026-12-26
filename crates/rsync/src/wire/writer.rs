use exn::ResultExt;
use tokio::io::{AsyncWrite, AsyncWriteExt as _};

use super::number::Number;
use super::{Index, Tag};
use crate::error::{Error, Result};

/// What the client is told, written as the version both speak has it. It is held until there is much, or [`flush`]
/// is asked for.
///
/// [`flush`]: Writer::flush
pub struct Writer<W> {
    to: W,
    version: i32,
    held: Vec<u8>,
    framed: bool,
    /// The last file named and the last sign that is none.
    last: (i32, i32),
}

impl<W: AsyncWrite + Unpin> Writer<W> {
    const MUCH: usize = 32 << 10;
    /// The most a client reads as one message: its `MAXPATHLEN`, which is 4096 where it is smallest.
    const LINE: usize = 4096;

    pub fn new(to: W) -> Self {
        Self { to, version: 0, held: Vec::new(), framed: false, last: (-1, 1) }
    }

    /// Writes on as this version reads.
    pub fn speak(&mut self, version: i32) {
        self.version = version;
    }

    /// Writes frames from here on.
    pub async fn frame(&mut self) -> Result<()> {
        self.flush().await?;
        self.framed = true;
        Ok(())
    }

    pub async fn bytes(&mut self, bytes: &[u8]) -> Result<()> {
        self.held.extend_from_slice(bytes);
        if self.held.len() >= Self::MUCH { self.send().await } else { Ok(()) }
    }

    pub async fn short(&mut self, number: u16) -> Result<()> {
        self.bytes(&number.to_le_bytes()).await
    }

    pub async fn int(&mut self, number: i32) -> Result<()> {
        self.bytes(&number.to_le_bytes()).await
    }

    pub async fn small(&mut self, number: u32) -> Result<()> {
        self.bytes(&Number::split(number.into(), 1)).await
    }

    /// Words, of which there are fewer than 128 bytes.
    pub async fn text(&mut self, text: &str) -> Result<()> {
        let length = u8::try_from(text.len()).ok().filter(|length| *length < 0x80);
        self.bytes(&[length.ok_or(Error::Strange("words that are too long"))?]).await?;
        self.bytes(text.as_bytes()).await
    }

    pub async fn index(&mut self, index: Index) -> Result<()> {
        let number = match index {
            Index::File(at) => i32::try_from(at).map_err(|_| Error::Strange("a list that is too long"))?,
            Index::Done => -1,
            Index::Swept => -3,
        };
        if self.version < 30 {
            return self.int(number).await;
        }
        if index == Index::Done {
            return self.bytes(&[0]).await;
        }
        let last = if number < 0 { &mut self.last.1 } else { &mut self.last.0 };
        let far = number.abs() - std::mem::replace(last, number.abs());
        if number < 0 {
            self.bytes(&[0xff]).await?;
        }
        match (u8::try_from(far), u16::try_from(far)) {
            (Ok(near @ 1..0xfe), _) => self.bytes(&[near]).await,
            (_, Ok(far @ ..0x8000)) => {
                let [high, low] = far.to_be_bytes();
                self.bytes(&[0xfe, high, low]).await
            }
            _ => {
                let [low, mid, upper, high] = number.abs().to_le_bytes();
                self.bytes(&[0xfe, high | 0x80, low, mid, upper]).await
            }
        }
    }

    /// Says something beside the protocol, after all that was written before.
    pub async fn say(&mut self, tag: Tag, bytes: &[u8]) -> Result<()> {
        self.send().await?;
        self.framed(tag, bytes).await
    }

    /// Says why this ends and with what code, and drops what was held. `false` when no frames are spoken yet, which
    /// leaves no way to say anything here.
    ///
    /// The client shows the words itself. What it is told beside the protocol it may never show: it stops once it has
    /// the code, and what carries the rest stops with it.
    pub async fn last(&mut self, words: &str, code: u32) -> Result<bool> {
        self.held.clear();
        if !self.framed {
            return Ok(false);
        }
        for line in words.split_inclusive('\n') {
            for piece in line.as_bytes().chunks(Self::LINE) {
                self.framed(Tag::Error, piece).await?;
            }
        }
        if self.version >= 31 {
            self.framed(Tag::Exit, &code.to_le_bytes()).await?;
        }
        self.flush().await?;
        Ok(true)
    }

    /// Sends what is held.
    pub async fn flush(&mut self) -> Result<()> {
        self.send().await?;
        self.to.flush().await.or_raise(|| Error::Gone)
    }

    async fn send(&mut self) -> Result<()> {
        if self.held.is_empty() {
            return Ok(());
        }
        let held = std::mem::take(&mut self.held);
        if !self.framed {
            return self.to.write_all(&held).await.or_raise(|| Error::Gone);
        }
        for piece in held.chunks(Self::MUCH) {
            self.framed(Tag::Bytes, piece).await?;
        }
        Ok(())
    }

    async fn framed(&mut self, tag: Tag, bytes: &[u8]) -> Result<()> {
        let length = u32::try_from(bytes.len()).ok().filter(|length| *length < 1 << 24);
        let [low, mid, high, _] = length.ok_or(Error::Strange("a message that is too long"))?.to_le_bytes();
        self.to.write_all(&[low, mid, high, tag as u8 + Tag::BIAS]).await.or_raise(|| Error::Gone)?;
        self.to.write_all(bytes).await.or_raise(|| Error::Gone)
    }
}
