use camino::Utf8Path;
use exn::ResultExt;
use gix_hash::ObjectId;
use gix_object::{Find as _, FindHeader as _, Kind};
use gix_odb::store::init::Options;

use crate::HASH;
use crate::error::{Error, Refusal, Result};
use crate::repo::broken;

/// The objects ink has, and those that just came.
pub struct Objects([gix_odb::Handle; 2]);

impl Objects {
    /// Those in both folders.
    pub fn open(folders: [&Utf8Path; 2]) -> Result<Self> {
        let open = |folder: &Utf8Path| {
            let mut opened =
                gix_odb::at_opts(folder.as_std_path(), HASH, None, Options::default()).or_raise(|| Error::Repo)?;
            // Nothing is added while this runs.
            opened.refresh_never();
            Ok::<_, exn::Exn<Error>>(opened)
        };
        let [old, new] = folders;
        Ok(Self([open(old)?, open(new)?]))
    }

    /// The kind of an object and how many bytes it takes; `None` when it is not here.
    pub fn header(&self, id: ObjectId) -> Result<Option<(Kind, u64)>> {
        for store in &self.0 {
            if let Some(header) = store.try_header(&id).map_err(broken)? {
                return Ok(Some((header.kind, header.size)));
            }
        }
        Ok(None)
    }

    /// The bytes of a file.
    pub fn file(&self, id: ObjectId) -> Result<Vec<u8>> {
        self.find(id, Kind::Blob)
    }

    /// The bytes of an object, which must be of this kind.
    pub fn find(&self, id: ObjectId, kind: Kind) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        for store in &self.0 {
            let found = store.try_find(&id, &mut bytes).map_err(broken)?;
            if let Some(found) = found.map(|found| found.kind) {
                if found != kind {
                    exn::bail!(Error::Refused(Refusal::Broken { id }));
                }
                return Ok(bytes);
            }
        }
        exn::bail!(Self::missing(id))
    }

    /// Says that an object is not here, and what to do.
    pub fn missing(id: ObjectId) -> Error {
        Error::Refused(Refusal::Missing { id })
    }
}
