use std::fs::File;
use std::io::{ErrorKind, Result};
use std::os::unix::fs::FileExt as _;

use model::Hash;

use super::list::List;
use super::{Boot, Span};

/// What the two heads of a pack lead to.
#[derive(Debug, Default)]
pub struct Read {
    /// The first head, as it was read.
    pub head: Option<Head>,
    /// The list of the site, which may be none that holds.
    pub list: Option<List>,
    /// The second head, when the list is the one it leads to, the first having none that holds.
    pub behind: Option<Head>,
}

/// The first bytes of a pack: where the list of its site is, and the hash of that list, so that a head which was read
/// while it changed, or half of which a power cut kept, is not believed. A second one after it is of the last site that
/// was safe on the disk: the first may be on the disk before what it leads to, and a power cut leaves it at nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Head {
    pub list: Span,
    pub hash: [u8; 32],
}

impl Head {
    const LEN: usize = 48;
    /// What the two take, before which nothing of a site is.
    const ROOM: usize = 2 * Self::LEN;
    /// How often it is read again when it changes meanwhile.
    const TRIES: usize = 8;

    /// Makes it the first head.
    pub fn put(&self, pack: &File) -> Result<()> {
        pack.write_all_at(&self.bytes(), 0)
    }

    /// Makes it both heads, as it is to be once all it leads to is safe on the disk. In one write, within a sector.
    pub fn keep(&self, pack: &File) -> Result<()> {
        let mut both = [0; Self::ROOM];
        for head in both.as_chunks_mut::<{ Self::LEN }>().0 {
            *head = self.bytes();
        }
        pack.write_all_at(&both, 0)
    }

    /// Leaves room for the two in a new pack.
    pub fn room(pack: &File) -> Result<()> {
        pack.write_all_at(&[0; Self::ROOM], 0)
    }

    fn bytes(&self) -> [u8; Self::LEN] {
        let mut bytes = [0; Self::LEN];
        let (span, hash) = bytes.split_at_mut(16);
        let (at, len) = span.split_at_mut(8);
        at.copy_from_slice(&self.list.at.to_le_bytes());
        len.copy_from_slice(&self.list.len.to_le_bytes());
        hash.copy_from_slice(&self.hash);
        bytes
    }

    /// The first one of a pack; `None` when it is too short to have one.
    pub fn of(pack: &File) -> Result<Option<Self>> {
        Self::at(pack, 0)
    }

    fn at(pack: &File, place: u64) -> Result<Option<Self>> {
        let mut bytes = [0; Self::LEN];
        match pack.read_exact_at(&mut bytes, place) {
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

    /// The list of a pack that holds, by the first head or, where that has none, the second. Nothing listed is outside
    /// the pack.
    pub fn list(pack: &File, boot: Option<&Boot>) -> Result<Read> {
        let (head, list) = Self::first(pack)?;
        if list.as_ref().is_some_and(|list| list.holds(boot)) {
            return Ok(Read { head, list, behind: None });
        }
        let second = Self::at(pack, Self::LEN as u64)?;
        let kept = second.map(|second| second.leads(pack)).transpose()?.flatten();
        Ok(match kept.filter(|kept| kept.safe) {
            Some(kept) => Read { head, list: Some(kept), behind: second },
            None => Read { head, list, behind: None },
        })
    }

    fn first(pack: &File) -> Result<(Option<Self>, Option<List>)> {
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
