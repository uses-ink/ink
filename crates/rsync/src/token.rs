mod inflate;

use tokio::io::AsyncRead;

use crate::error::{Error, Result};
use crate::wire::Reader;
use inflate::Inflate;

/// How the bytes of files are compressed on their way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase")]
pub enum Squeeze {
    /// Deflate, over the bytes sent alone.
    Zlibx,
    /// Deflate, which looks back into the blocks not sent too.
    Zlib,
    /// Not at all.
    None,
}

impl Squeeze {
    /// Those a client may pick from, the best first.
    pub const OFFERED: [Self; 3] = [Self::Zlibx, Self::Zlib, Self::None];
}

/// The next step to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// These bytes, left where the caller asked for them.
    Bytes,
    /// The block at this place of the file here.
    Block(u32),
    /// That was all.
    End,
}

/// Reads the steps to one file after another.
pub enum Tokens {
    Plain { left: usize },
    Squeezed(Box<Inflate>),
}

impl Tokens {
    /// The most bytes given at once.
    const PIECE: usize = 32 << 10;

    pub fn new(squeeze: Squeeze) -> Self {
        match squeeze {
            Squeeze::None => Self::Plain { left: 0 },
            Squeeze::Zlib => Self::Squeezed(Box::new(Inflate::new(true))),
            Squeeze::Zlibx => Self::Squeezed(Box::new(Inflate::new(false))),
        }
    }

    /// The next step, its bytes put in `piece`.
    pub async fn next<R: AsyncRead + Unpin>(&mut self, from: &mut Reader<R>, piece: &mut Vec<u8>) -> Result<Token> {
        let left = match self {
            Self::Squeezed(inflate) => return inflate.next(from, piece).await,
            Self::Plain { left } => left,
        };
        if *left == 0 {
            match from.int().await? {
                0 => return Ok(Token::End),
                back @ ..0 => return Ok(Token::Block((-1 - back).cast_unsigned())),
                bytes => *left = usize::try_from(bytes).map_err(|_| Error::Strange("a piece that is too long"))?,
            }
        }
        piece.resize((*left).min(Self::PIECE), 0);
        from.exact(piece).await?;
        *left -= piece.len();
        Ok(Token::Bytes)
    }

    /// Whether blocks that are not sent have to be known to read what comes after them.
    pub fn looks_back(&self) -> bool {
        matches!(self, Self::Squeezed(inflate) if inflate.looks_back)
    }

    /// Takes note of a block that was not sent, which later bytes may look back into.
    pub fn see(&mut self, block: &[u8]) -> Result<()> {
        match self {
            Self::Plain { .. } => Ok(()),
            Self::Squeezed(inflate) => inflate.see(block),
        }
    }
}
