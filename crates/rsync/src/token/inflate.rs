use flate2::{Decompress, FlushDecompress, Status};
use tokio::io::AsyncRead;

use super::{Token, Tokens};
use crate::error::{Error, Result};
use crate::wire::Reader;

/// Reads steps whose bytes are deflated: one stream for a whole file, of which each piece lacks the marker it ended
/// in.
pub struct Inflate {
    stream: Decompress,
    /// Blocks that are not sent are part of the stream.
    pub looks_back: bool,
    /// Compressed bytes, and how many are used up.
    input: Vec<u8>,
    used: usize,
    /// The last block named.
    block: u32,
    state: State,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Between two pieces.
    Idle,
    /// In a piece.
    Piece,
    /// After a piece, which may go on.
    Ended,
    /// In the marker that was left out, with what comes after it.
    Marker { flag: u8 },
    /// So many blocks more follow the last.
    Run { left: u16 },
}

impl Inflate {
    /// What ends a piece of a deflate stream that is flushed.
    const MARKER: [u8; 4] = [0, 0, 0xff, 0xff];
    const PIECE: u8 = 0x40;
    const NEAR: u8 = 0x80;
    const FAR: u8 = 0x20;

    pub fn new(looks_back: bool) -> Self {
        let stream = Decompress::new(false);
        Self { stream, looks_back, input: Vec::new(), used: 0, block: 0, state: State::Idle }
    }

    pub async fn next<R: AsyncRead + Unpin>(&mut self, from: &mut Reader<R>, piece: &mut Vec<u8>) -> Result<Token> {
        loop {
            match self.state {
                State::Piece | State::Marker { .. } => {
                    if self.fill(piece)? {
                        return Ok(Token::Bytes);
                    }
                    if let State::Marker { flag } = self.state {
                        self.state = State::Idle;
                        return self.token(flag, from).await;
                    }
                    self.state = State::Ended;
                }
                State::Run { left } => {
                    self.state = if left > 1 { State::Run { left: left - 1 } } else { State::Idle };
                    self.block = self.block.checked_add(1).ok_or(Error::Strange("a block that is no block"))?;
                    return Ok(Token::Block(self.block));
                }
                State::Idle | State::Ended => {
                    let flag = from.byte().await?;
                    if flag & 0xc0 == Self::PIECE {
                        let length = usize::from(flag & 0x3f) << 8 | usize::from(from.byte().await?);
                        (self.input, self.used) = (from.bytes(length).await?, 0);
                        self.state = State::Piece;
                    } else if self.state == State::Ended {
                        (self.input, self.used) = (Self::MARKER.to_vec(), 0);
                        self.state = State::Marker { flag };
                    } else {
                        return self.token(flag, from).await;
                    }
                }
            }
        }
    }

    /// What a flag says that is no piece.
    async fn token<R: AsyncRead + Unpin>(&mut self, flag: u8, from: &mut Reader<R>) -> Result<Token> {
        let run = if flag & Self::NEAR != 0 {
            self.block = self.block.saturating_add(u32::from(flag & 0x3f));
            flag & 0x40 != 0
        } else if flag & !1 == Self::FAR {
            self.block = u32::try_from(from.int().await?).map_err(|_| Error::Strange("a block that is no block"))?;
            flag & 1 != 0
        } else if flag == 0 {
            self.stream.reset(false);
            self.block = 0;
            return Ok(Token::End);
        } else {
            exn::bail!(Error::Strange("a step that is no step"))
        };
        if run {
            let left = from.short().await?;
            if left == 0 {
                exn::bail!(Error::Strange("a run of no blocks"));
            }
            self.state = State::Run { left };
        }
        Ok(Token::Block(self.block))
    }

    /// Puts what comes out next in `piece`; `false` when the input holds nothing more.
    fn fill(&mut self, piece: &mut Vec<u8>) -> Result<bool> {
        piece.clear();
        piece.reserve(Tokens::PIECE);
        let input = self.input.get(self.used..).unwrap_or_default();
        self.used += Self::inflate(&mut self.stream, input, piece)?;
        Ok(!piece.is_empty())
    }

    /// Inflates into the room `output` has, and says how much of the input that took.
    fn inflate(stream: &mut Decompress, input: &[u8], output: &mut Vec<u8>) -> Result<usize> {
        let (before, room) = (stream.total_in(), output.capacity() - output.len());
        let had = output.len();
        let status = stream.decompress_vec(input, output, FlushDecompress::Sync);
        let used = usize::try_from(stream.total_in() - before).unwrap_or(input.len());
        let stuck = used < input.len() && output.len() - had < room;
        match status {
            Ok(Status::Ok | Status::BufError) if !stuck => Ok(used),
            _ => exn::bail!(Error::Strange("compressed bytes that are broken")),
        }
    }

    /// Adds a block that was not sent to the stream, as a piece stored in it as it is.
    pub fn see(&mut self, block: &[u8]) -> Result<()> {
        if !self.looks_back {
            return Ok(());
        }
        let length = u16::try_from(block.len()).map_err(|_| Error::Strange("a block that is too long"))?;
        let ([low, high], [low_not, high_not]) = (length.to_le_bytes(), (!length).to_le_bytes());
        let mut output = Vec::with_capacity(block.len() + 1);
        for input in [&[0, low, high, low_not, high_not][..], block] {
            Self::inflate(&mut self.stream, input, &mut output)?;
        }
        Ok(())
    }
}
