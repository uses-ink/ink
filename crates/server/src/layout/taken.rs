//! All there is of one writer, set aside to be read.

use camino::Utf8Path;
use disk::{Hold, Snapshot};
use exn::ResultExt;
use model::Handle;
use strum::VariantArray as _;

use super::Layout;
use super::writer::Own;
use crate::error::Error;

impl Layout {
    /// What is in a writer's own folder, under `<handle>/` of a snapshot, taken at the cost of a name for each file. With
    /// their hold, no undo swaps their folders meanwhile and nobody deletes them.
    pub(crate) fn snapshot(&self, _hold: &Hold, handle: &Handle) -> exn::Result<Snapshot, Error> {
        self.direct(handle)?;
        let scratch = self.scratch();
        Self::make(&scratch)?;
        let failed = || Error::Keep { path: self.writer(handle) };
        let snapshot = Snapshot::new(&scratch).or_raise(failed)?;
        for what in Own::VARIANTS {
            let name = Utf8Path::new(handle.as_str()).join(what.as_ref());
            snapshot.take(&self.own(handle, *what), &name).or_raise(failed)?;
        }
        Ok(snapshot)
    }
}
