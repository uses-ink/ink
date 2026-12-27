use std::collections::BTreeMap;

use model::{Handle, Why};

use super::Writers;
use crate::error::Error;

/// Who came by one invite of the host, however they asked each other in. Those who are gone count, for nobody else gets their
/// names: one person who asks in names of their own gets no more by it.
impl Writers {
    /// How many came by the same one as this writer, who is one of them.
    ///
    /// # Errors
    /// When the folder of writers cannot be read.
    pub(crate) fn together(&self, giver: &Handle) -> exn::Result<usize, Error> {
        let all = self.list()?;
        for error in &all.bad {
            // They count for nobody, and those they let in begin a tree of their own: that keeps nobody out.
            tracing::error!(error = %Why::of(error), "who let this writer in is not known");
        }
        let from: BTreeMap<_, _> = all.there.into_iter().map(|(handle, writer)| (handle, writer.from)).collect();
        let first = Self::first(&from, giver);
        Ok(from.keys().filter(|handle| Self::first(&from, handle) == first).count())
    }

    /// Who came by the invite of the host that led to this one.
    fn first<'a>(from: &'a BTreeMap<Handle, Option<Handle>>, handle: &'a Handle) -> &'a Handle {
        let mut first = handle;
        // No longer than there are writers: files that were edited may say that two let each other in.
        for _ in from {
            match from.get(first) {
                Some(Some(before)) if from.contains_key(before) => first = before,
                _ => break,
            }
        }
        first
    }
}
