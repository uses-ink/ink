use std::borrow::Cow;

use model::{Over, Problem};

use super::Found;
use crate::markdown::Reader;
use crate::scan::Blob;

impl Found<'_> {
    /// The text of a file, unless it is not UTF-8 or more than the host reads.
    pub(super) fn text<'t>(blob: &'t Blob, reader: Reader<'_>) -> Result<Cow<'t, str>, Problem> {
        if blob.bytes.len() > reader.text {
            return Err(Problem::FileBig(Over { size: blob.bytes.len().into(), limit: reader.text.into() }));
        }
        blob.text().map_err(|_| Problem::FileText)
    }
}
