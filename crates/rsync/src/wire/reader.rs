use exn::ResultExt;
use tokio::io::{AsyncRead, AsyncReadExt as _, BufReader};

use super::number::Number;
use super::{Index, Tag};
use crate::error::{Error, Result};

/// What the client sends, read as the version both speak has it.
pub struct Reader<R> {
    from: BufReader<R>,
    version: i32,
    /// How much is left of the frame, once there are frames.
    left: Option<usize>,
    /// How much more may be said before the files; `None` once they come.
    said: Option<usize>,
    /// The last file named and the last sign that is none: each one is told by how far it is from that.
    last: (u32, u32),
    unread: bool,
}

impl<R: AsyncRead + Unpin> Reader<R> {
    /// Reads `from` a client, which may say no more than `said` bytes before its files.
    pub fn new(from: R, said: usize) -> Self {
        Self {
            from: BufReader::with_capacity(64 << 10, from),
            version: 0,
            left: None,
            said: Some(said),
            last: (u32::MAX, 1),
            unread: false,
        }
    }

    /// Reads on as this version writes.
    pub fn speak(&mut self, version: i32) {
        self.version = version;
    }

    /// Reads frames from here on.
    pub fn frame(&mut self) {
        self.left = Some(0);
    }

    /// Everything before the files is said. What comes now is held a piece at a time.
    pub fn listed(&mut self) {
        self.said = None;
    }

    /// Takes note that so many bytes are to be held.
    pub fn hold(&mut self, bytes: usize) -> Result<()> {
        if let Some(said) = &mut self.said {
            *said = said.checked_sub(bytes).ok_or(Error::Long)?;
        }
        Ok(())
    }

    /// Whether the sender said it could not read all there is.
    pub fn unread(&self) -> bool {
        self.unread
    }

    /// Notes that the sender could not read all there is, when `code` says so.
    pub fn note(&mut self, code: i32) {
        self.unread |= code != 0;
    }

    /// Fills `bytes`.
    pub async fn exact(&mut self, bytes: &mut [u8]) -> Result<()> {
        let mut rest = bytes;
        while !rest.is_empty() {
            let here = match self.left {
                None => rest.len(),
                Some(0) => {
                    self.next().await?;
                    continue;
                }
                Some(left) => left.min(rest.len()),
            };
            let (now, later) = rest.split_at_mut_checked(here).unwrap_or_default();
            self.from.read_exact(now).await.or_raise(|| Error::Gone)?;
            self.left = self.left.map(|left| left - here);
            rest = later;
        }
        Ok(())
    }

    /// Reads the start of the next frame, and all of one that holds no part of the protocol.
    async fn next(&mut self) -> Result<()> {
        let head = self.from.read_u32_le().await.or_raise(|| Error::Gone)?;
        let [low, mid, high, tag] = head.to_le_bytes();
        let length = u32::from_le_bytes([low, mid, high, 0]) as usize;
        let tag = tag.checked_sub(Tag::BIAS).and_then(Tag::from_repr).ok_or(Error::Strange("an unknown message"))?;
        if tag == Tag::Bytes {
            self.left = Some(length);
            return Ok(());
        }
        let mut said = (&mut self.from).take(length as u64);
        tokio::io::copy(&mut said, &mut tokio::io::sink()).await.or_raise(|| Error::Gone)?;
        if said.limit() > 0 {
            exn::bail!(Error::Gone);
        }
        match tag {
            Tag::Unread => self.unread = true,
            Tag::Exit => exn::bail!(Error::Stopped),
            // The client has shown its user what it says in words, and a file that does not come is just not kept.
            _ => {}
        }
        Ok(())
    }

    async fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.hold(N)?;
        let mut bytes = [0; N];
        self.exact(&mut bytes).await?;
        Ok(bytes)
    }

    pub async fn bytes(&mut self, length: usize) -> Result<Vec<u8>> {
        self.hold(length)?;
        let mut bytes = vec![0; length];
        self.exact(&mut bytes).await?;
        Ok(bytes)
    }

    pub async fn byte(&mut self) -> Result<u8> {
        let [byte] = self.array().await?;
        Ok(byte)
    }

    pub async fn short(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array().await?))
    }

    pub async fn int(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.array().await?))
    }

    /// A number of 64 bits, in no less than `least` bytes, whatever the version.
    pub async fn number(&mut self, least: usize) -> Result<u64> {
        let first = self.byte().await?;
        let rest = self.bytes(least - 1 + Number::more(first)).await?;
        Ok(Number::join(first, &rest).ok_or(Error::Strange("a number that is too long"))?)
    }

    /// A number of 32 bits, short when it is small.
    pub async fn small(&mut self) -> Result<i32> {
        let number = self.number(1).await?;
        let number = u32::try_from(number).map_err(|_| Error::Strange("a number that is too long"))?;
        Ok(number.cast_signed())
    }

    /// A number of 32 bits, which only later versions write short.
    pub async fn id(&mut self) -> Result<i32> {
        if self.version < 30 { self.int().await } else { self.small().await }
    }

    /// A number of 64 bits, in no less than `least` bytes.
    pub async fn long(&mut self, least: usize) -> Result<i64> {
        if self.version >= 30 {
            return Ok(self.number(least).await?.cast_signed());
        }
        match self.int().await? {
            -1 => Ok(i64::from_le_bytes(self.array().await?)),
            number => Ok(number.into()),
        }
    }

    /// Words.
    pub async fn text(&mut self) -> Result<Vec<u8>> {
        let mut length = usize::from(self.byte().await?);
        if length & 0x80 != 0 {
            length = (length & 0x7f) << 8 | usize::from(self.byte().await?);
        }
        self.bytes(length).await
    }

    /// Which file comes next, or what comes in place of one.
    pub async fn index(&mut self) -> Result<Index> {
        const FAR: u8 = 0xfe;
        const SIGN: u8 = 0xff;
        if self.version < 30 {
            return Self::meant(self.int().await?);
        }
        let mut first = self.byte().await?;
        if first == 0 {
            return Ok(Index::Done);
        }
        let sign = first == SIGN;
        if sign {
            first = self.byte().await?;
        }
        let last = if sign { self.last.1 } else { self.last.0 };
        let number = if first == FAR {
            let [high, low] = self.array().await?;
            if high & 0x80 == 0 {
                last.wrapping_add(u16::from_be_bytes([high, low]).into())
            } else {
                let [mid, upper] = self.array().await?;
                u32::from_le_bytes([low, mid, upper, high & 0x7f])
            }
        } else {
            last.wrapping_add(first.into())
        };
        *(if sign { &mut self.last.1 } else { &mut self.last.0 }) = number;
        let number = i32::try_from(number).map_err(|_| Error::Strange("a file that is not in the list"))?;
        Self::meant(if sign { -number } else { number })
    }

    fn meant(number: i32) -> Result<Index> {
        match number {
            -1 => Ok(Index::Done),
            -3 => Ok(Index::Swept),
            _ => {
                Ok(Index::File(usize::try_from(number).map_err(|_| Error::Strange("a file that is not in the list"))?))
            }
        }
    }
}
