//! A client written by hand.

use std::pin::Pin;
use std::task::{Context, Poll};

use md4::{Digest as _, Md4};
use tokio::io::{AsyncRead, ReadBuf};

/// What the server salts sums with here. It halves what it is given.
pub const SEED: u32 = 7;
pub const DONE: i32 = -1;

/// Has the other side take its turn before each read, as the network does: a client answers what it was asked.
pub struct Turns<'a>(pub &'a [u8], pub bool);

impl AsyncRead for Turns<'_> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        self.1 = !self.1;
        if self.1 {
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        // One byte, so that nothing is read before its turn.
        if let Some((next, rest)) = self.0.split_first() {
            buf.put_slice(&[*next]);
            self.0 = rest;
        }
        Poll::Ready(Ok(()))
    }
}

/// What a client says, piece by piece.
#[derive(Default)]
pub struct Said(pub Vec<u8>);

impl Said {
    /// The start of a session: the version, no rules, and the top folder.
    pub fn hello() -> Self {
        Self::default().int(27).int(0).entry(".", 0, 0o040_755)
    }

    pub fn int(mut self, number: i32) -> Self {
        self.0.extend(number.to_le_bytes());
        self
    }

    pub fn entry(mut self, name: &str, bytes: i32, mode: i32) -> Self {
        self.0.extend([1, u8::try_from(name.len()).unwrap()]);
        self.0.extend(name.as_bytes());
        self.int(bytes).int(1_700_000_000).int(mode)
    }

    pub fn file(self, name: &str, bytes: i32) -> Self {
        self.entry(name, bytes, 0o100_644)
    }

    /// The end of the list, and whether the client could read all.
    pub fn listed(mut self, unread: i32) -> Self {
        self.0.push(0);
        self.int(unread)
    }

    /// A file by its place, all of it sent, with the sum of `sum`.
    pub fn sent(self, at: i32, text: &str, sum: &str) -> Self {
        let mut said = self.int(at).int(0).int(0).int(0).int(0).int(i32::try_from(text.len()).unwrap());
        said.0.extend(text.as_bytes());
        said = said.int(0);
        said.0.extend(Md4::new().chain_update(SEED.to_le_bytes()).chain_update(sum).finalize());
        said
    }

    pub fn bye(self) -> Self {
        self.int(DONE).int(DONE)
    }
}
