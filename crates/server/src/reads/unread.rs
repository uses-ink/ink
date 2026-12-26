use model::{Handle, Why};

use super::run::{Hour, Step as _};
use super::{Count, Day, Reads};
use crate::error::Error;
use crate::kept::Kept;

/// Numbers nobody can read, which are put aside for the host to look at.
impl Reads {
    /// What is written down. A file that holds something else is put beside it, and counting begins anew.
    pub(super) fn known(&self, handle: &Handle) -> exn::Result<Count, Error> {
        let kept = Kept::<Count>::at(self.layout.reads(handle));
        kept.read().map(Option::unwrap_or_default).or_else(|error| {
            let beside = self.layout.unread(handle);
            if !kept.shelve(&beside)? {
                return Err(error);
            }
            let why = Why::of(&error);
            tracing::error!(%handle, %beside, error = %why, "how often a site was read is lost: ink cannot read the file, and counts anew");
            let count = Count { anew: Some(Day::of(self.now())), ..Count::default() };
            kept.replace(&count)?;
            Ok(count)
        })
    }

    /// Deletes what was put aside once that is as long ago as hours are kept: nobody can tell what is in it, so all of it
    /// goes with what goes first. Where no day is known, or one that is yet to come, it was put aside today.
    pub(super) fn expire(&self, handle: &Handle, count: &mut Count, today: Day) {
        let aside = Kept::<Count>::at(self.layout.unread(handle));
        let gone = aside.exists().and_then(|there| {
            if !there {
                return Ok(false);
            }
            let since = *count.anew.insert(count.anew.filter(|day| *day <= today).unwrap_or(today));
            if today.after(since) < Hour::DAYS.into() { Ok(false) } else { aside.delete() }
        });
        match gone {
            Ok(true) => tracing::info!(%handle, "the numbers nobody could read are deleted"),
            Ok(false) => {}
            Err(error) => {
                tracing::error!(%handle, error = %Why::of(&error), "numbers nobody can read are there still");
            }
        }
    }
}
