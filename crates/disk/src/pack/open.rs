//! A pack as it is found in its folder, or made there.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::ErrorKind;

use camino::Utf8PathBuf;
use exn::ResultExt;
use model::Hash;

use super::{Boot, Head, List, Pack};
use crate::Squeeze;
use crate::error::Error;

impl Pack {
    /// The pack in `folder`, which is made when it is not there, for sites compressed as `squeeze` says. It waits for
    /// whoever writes there now. `boot` is when this system was started.
    ///
    /// # Errors
    /// When the folder cannot be read or written.
    pub fn open(folder: impl Into<Utf8PathBuf>, squeeze: Squeeze, boot: Option<Boot>) -> exn::Result<Self, Error> {
        let folder = folder.into();
        let failed = || Error::Write { path: folder.clone() };
        std::fs::create_dir_all(&folder).or_raise(failed)?;
        let own = File::open(&folder).or_raise(failed)?;
        own.lock().or_raise(failed)?;
        let made = Hash::digest(&(squeeze.digest(), Self::LAYOUT));
        let there = match File::options().read(true).write(true).open(folder.join(Self::NAME)) {
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            opened => {
                let file = opened.or_raise(failed)?;
                let read = Head::list(&file, boot.as_ref());
                let read = read.or_raise(|| Error::Read { path: folder.join(Self::NAME) })?;
                let list = read.list.filter(|list| list.holds(boot.as_ref()) && list.squeeze == made);
                // The first head leads nowhere: it is the second again, or readers go on finding it so.
                if let Some(second) = read.behind.filter(|_| list.is_some()) {
                    second.put(&file).or_raise(failed)?;
                }
                list.map(|list| (file, list))
            }
        };
        let placed = there.is_some();
        // Else beside what is there: it may be served still.
        let (file, list) = match there {
            // What is written to it from now on is of this start, whichever the site is of.
            Some((file, list)) => (file, List { boot, ..list }),
            None => (
                Self::beside(&folder)?,
                List {
                    squeeze: made,
                    by: None,
                    boot,
                    safe: false,
                    files: BTreeMap::new(),
                    record: None,
                    account: None,
                },
            ),
        };
        let named = placed && list.safe;
        let account = list.account.clone();
        Ok(Self { folder, _own: own, squeeze, by: None, account, file, placed, named, list, last: None })
    }
}
