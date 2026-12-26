use std::time::{Duration, SystemTime};

use tokio::io::AsyncRead;

use super::marks::Marks;
use super::{Entry, Kind};
use crate::error::{Error, Result};
use crate::order::Fields;
use crate::terms::{Able, Terms};
use crate::wire::Reader;

/// Reads entries, each of which says only how it is unlike the one before.
pub struct Entries {
    fields: Fields,
    terms: Terms,
    name: Vec<u8>,
    mode: u32,
    changed: i64,
    /// Before 30, the name whose folder all is sent of, while the entries are in it.
    under: Option<Vec<u8>>,
}

impl Entries {
    pub fn new(fields: Fields, terms: Terms) -> Self {
        Self { fields, terms, name: Vec::new(), mode: 0, changed: 0, under: None }
    }

    /// The next entry, or `None` at the end of the list.
    pub async fn next<R: AsyncRead + Unpin>(&mut self, from: &mut Reader<R>) -> Result<Option<Entry>> {
        let Some(marks) = self.marks(from).await? else { return Ok(None) };
        let (raw, name) = self.name(marks, from).await?;
        let bytes = u64::try_from(from.long(3).await?).map_err(|_| Error::Strange("a size below zero"))?;
        if !marks.contains(Marks::SAME_TIME) {
            self.changed = match self.terms.version {
                30.. => from.long(4).await?,
                _ => from.int().await?.cast_unsigned().into(),
            };
        }
        let nanos = if marks.contains(Marks::NANOS) { from.small().await? } else { 0 };
        if !marks.contains(Marks::SAME_MODE) {
            self.mode = from.int().await?.cast_unsigned();
        }
        let kind = self.kind()?;
        self.rest(marks, kind, from).await?;
        let summed = self.fields.sums && (kind == Kind::File || self.terms.version < 28);
        let sum = from.bytes(if summed { self.terms.sum.length() } else { 0 }).await?;
        if name == b"." && kind != Kind::Folder {
            exn::bail!(Error::Strange("a file without a name"));
        }
        let whole = kind == Kind::Folder && self.whole(marks, &raw);
        self.name = raw;
        let changed = Self::moment(self.changed, nanos)?;
        Ok(Some(Entry { name, kind, bytes, changed, sum, whole, twice: false }))
    }

    async fn marks<R: AsyncRead + Unpin>(&self, from: &mut Reader<R>) -> Result<Option<Marks>> {
        if self.terms.able.contains(Able::MARKS) {
            let marks = from.small().await?;
            if marks == 0 {
                let code = from.small().await?;
                from.note(code);
                return Ok(None);
            }
            return Ok(Some(Marks::from_bits_retain(marks.cast_unsigned())));
        }
        let mut marks = Marks::from_bits_retain(from.byte().await?.into());
        if marks.is_empty() {
            return Ok(None);
        }
        if self.terms.version >= 28 && marks.contains(Marks::MORE) {
            marks |= Marks::from_bits_retain(u32::from(from.byte().await?) << 8);
        }
        if self.terms.version >= 30 && marks == Marks::MORE | Marks::FAILED {
            let code = from.small().await?;
            from.note(code);
            return Ok(None);
        }
        Ok(Some(marks))
    }

    /// The name as it was sent, and without what says nothing in it.
    async fn name<R: AsyncRead + Unpin>(&self, marks: Marks, from: &mut Reader<R>) -> Result<(Vec<u8>, Vec<u8>)> {
        let same = if marks.contains(Marks::SAME_NAME) { from.byte().await? } else { 0 };
        let more = if marks.contains(Marks::LONG_NAME) { from.id().await? } else { from.byte().await?.into() };
        let more = usize::try_from(more).ok();
        let (Some(same), Some(more)) = (self.name.get(..usize::from(same)), more) else {
            exn::bail!(Error::Strange("a name that is too long"));
        };
        let raw = [same, &from.bytes(more).await?].concat();
        if raw.is_empty() || raw.starts_with(b"/") {
            exn::bail!(Error::Strange("a name that starts at the top"));
        }
        let parts: Vec<&[u8]> = raw.split(|byte| *byte == b'/').filter(|part| !matches!(part, [] | [b'.'])).collect();
        if parts.contains(&&b".."[..]) {
            exn::bail!(Error::Strange("a name that leads out of the folder"));
        }
        let name = if parts.is_empty() { b".".to_vec() } else { parts.join(&b'/') };
        Ok((raw, name))
    }

    fn kind(&self) -> Result<Kind> {
        match self.mode & 0o170_000 {
            0o100_000 => Ok(Kind::File),
            0o040_000 => Ok(Kind::Folder),
            0o120_000 => Ok(Kind::Link),
            0o020_000 | 0o060_000 | 0o010_000 | 0o140_000 => Ok(Kind::Other),
            _ => exn::bail!(Error::Strange("a thing of no kind")),
        }
    }

    /// Reads past what ink keeps nothing of: owners, devices, where links lead.
    async fn rest<R: AsyncRead + Unpin>(&self, marks: Marks, kind: Kind, from: &mut Reader<R>) -> Result<()> {
        let (fields, version) = (self.fields, self.terms.version);
        if fields.visits && kind != Kind::Folder && !marks.contains(Marks::SAME_VISIT) {
            // It came with a later rsync, which writes it the later way to all.
            from.number(4).await?;
        }
        let people = [
            (fields.owner, Marks::SAME_OWNER, Marks::OWNER_NAME),
            (fields.group, Marks::SAME_GROUP, Marks::GROUP_NAME),
        ];
        for (_, _, named) in people.into_iter().filter(|(sent, same, _)| *sent && !marks.contains(*same)) {
            from.id().await?;
            if version >= 30 && marks.contains(named) {
                name(from).await?;
            }
        }
        if kind == Kind::Other {
            let special = matches!(self.mode & 0o170_000, 0o010_000 | 0o140_000);
            let numbered = if special { fields.specials && version < 31 } else { fields.devices };
            if numbered {
                Self::device(marks, version, from).await?;
            }
        }
        if fields.links && kind == Kind::Link {
            let length = usize::try_from(from.id().await?).ok();
            from.bytes(length.ok_or(Error::Strange("a link that is too long"))?).await?;
        }
        Ok(())
    }

    async fn device<R: AsyncRead + Unpin>(marks: Marks, version: i32, from: &mut Reader<R>) -> Result<()> {
        if version < 28 {
            // What is `MORE` later was then that the number is the same.
            return if marks.contains(Marks::MORE) { Ok(()) } else { from.int().await.map(drop) };
        }
        if !marks.contains(Marks::SAME_MAJOR) {
            from.id().await?;
        }
        match version {
            30.. => from.small().await.map(drop),
            _ if marks.contains(Marks::GROUP_NAME) => from.byte().await.map(drop),
            _ => from.int().await.map(drop),
        }
    }

    /// Whether all there is in this folder is sent, which before 30 shows only in where it is in the list.
    fn whole(&mut self, marks: Marks, raw: &[u8]) -> bool {
        if self.terms.version >= 30 {
            return !marks.contains(Marks::SAME_MAJOR);
        }
        if marks.contains(Marks::TOP) {
            let top = if raw == b"." { &b""[..] } else { raw };
            let top = if self.fields.relative { top.strip_suffix(b"/.").unwrap_or(top) } else { top };
            self.under = self.fields.deep.then(|| top.to_vec());
            return true;
        }
        let within = |top: &Vec<u8>| {
            let inside = raw.strip_prefix(top.as_slice()).is_some_and(|rest| rest.starts_with(b"/"));
            !self.fields.relative || top.is_empty() || inside
        };
        let whole = self.under.as_ref().is_some_and(within);
        if !whole {
            self.under = None;
        }
        whole
    }

    fn moment(seconds: i64, nanos: i32) -> Result<SystemTime> {
        let far = Duration::from_secs(seconds.unsigned_abs());
        let start = SystemTime::UNIX_EPOCH;
        let moment = if seconds < 0 { start.checked_sub(far) } else { start.checked_add(far) };
        let nanos = u32::try_from(nanos).ok().filter(|nanos| *nanos < 1_000_000_000);
        let moment =
            moment.zip(nanos).and_then(|(moment, nanos)| moment.checked_add(Duration::from_nanos(nanos.into())));
        Ok(moment.ok_or(Error::Strange("a time that is no time"))?)
    }
}

/// Reads past the name of an owner or a group.
pub async fn name<R: AsyncRead + Unpin>(from: &mut Reader<R>) -> Result<()> {
    let length = from.byte().await?;
    from.bytes(length.into()).await.map(drop)
}
