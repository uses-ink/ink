use disk::{Held, Published};
use exn::ResultExt;
use jiff::Timestamp;
use model::Handle;

use super::{Writer, Writers};
use crate::error::Error;
use crate::kept::All;

/// A writer as the host sees them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    /// What is known of them.
    pub writer: Writer,
    /// How many invites they have left to give.
    pub gifts: usize,
    /// What their folder holds, once they sent something.
    pub held: Option<Held>,
    /// When their site was last built.
    pub built: Option<Timestamp>,
}

impl Writers {
    /// Every writer, by handle. It counts all they have sent.
    ///
    /// # Errors
    /// When the folder they are in cannot be read.
    pub fn seen(&self) -> exn::Result<All<(Handle, Seen)>, Error> {
        let seen = |(handle, writer): (Handle, Writer)| {
            let (folder, site) = (self.layout.folder(&handle), self.layout.site(&handle));
            let held = folder.exists().then(|| Held::of(&folder)).transpose();
            let held = held.or_raise(|| Error::Keep { path: folder.clone() })?;
            let built = Published::made(&site).or_raise(|| Error::Keep { path: site.clone() })?;
            let built = built.and_then(|built| Timestamp::try_from(built).ok());
            let seen = Seen { gifts: self.unused(&handle)?.len(), writer, held, built };
            Ok(Some((handle, seen)))
        };
        Ok(self.list()?.each(seen))
    }
}
