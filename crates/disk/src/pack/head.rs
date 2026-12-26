use std::fs::File;
use std::io::{ErrorKind, Result};
use std::os::unix::fs::FileExt as _;

use model::Hash;

use super::Span;
use super::list::List;

/// The first bytes of a pack: where the list of its site is, and the hash of that list, so that a head which was read
/// while it changed, or half of which a power cut kept, is not believed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Head {
    pub list: Span,
    pub hash: [u8; 32],
}

impl Head {
    const LEN: usize = 48;
    /// How often it is read again when it changes meanwhile.
    const TRIES: usize = 8;

    /// Writes it to its place.
    pub fn put(&self, pack: &File) -> Result<()> {
        let mut bytes = [0; Self::LEN];
        let (span, hash) = bytes.split_at_mut(16);
        let (at, len) = span.split_at_mut(8);
        at.copy_from_slice(&self.list.at.to_le_bytes());
        len.copy_from_slice(&self.list.len.to_le_bytes());
        hash.copy_from_slice(&self.hash);
        pack.write_all_at(&bytes, 0)
    }

    /// The one of a pack; `None` when it is too short to have one.
    pub fn of(pack: &File) -> Result<Option<Self>> {
        let mut bytes = [0; Self::LEN];
        match pack.read_exact_at(&mut bytes, 0) {
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
            read => read?,
        }
        Ok(Self::parse(&bytes))
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let (at, rest) = bytes.split_first_chunk()?;
        let (len, rest) = rest.split_first_chunk()?;
        let list = Span { at: u64::from_le_bytes(*at), len: u64::from_le_bytes(*len) };
        Some(Self { list, hash: *rest.first_chunk()? })
    }

    /// The one of a pack and the list it leads to, neither of which may be there. Nothing listed is outside the pack.
    pub fn list(pack: &File) -> Result<(Option<Self>, Option<List>)> {
        for _ in 0..Self::TRIES {
            let head = Self::of(pack)?;
            let list = head.map(|head| head.leads(pack)).transpose()?.flatten();
            // With none, it is as it was, or it changed meanwhile.
            if list.is_some() || Self::of(pack)? == head {
                return Ok((head, list));
            }
        }
        Err(ErrorKind::WouldBlock.into())
    }

    fn leads(&self, pack: &File) -> Result<Option<List>> {
        let len = pack.metadata()?.len();
        let within = self.list.len <= List::MOST && self.list.within(len);
        let Some(bytes) = usize::try_from(self.list.len).ok().filter(|_| within) else { return Ok(None) };
        let mut text = vec![0; bytes];
        pack.read_exact_at(&mut text, self.list.at)?;
        if *Hash::of(&text).as_bytes() != self.hash {
            return Ok(None);
        }
        Ok(serde_json::from_slice::<List>(&text).ok().filter(|list| list.within(len)))
    }
}
