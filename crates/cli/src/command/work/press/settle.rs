use disk::Pack;
use exn::ResultExt;
use model::Answer;
use show::Screen;
use site::Cache;
use store::{Disk, Shelf};

use super::Press;
use crate::Failure;
use crate::error::Error;

impl Press {
    /// Does what the site can be live without: its compressed copies, its safety, and room in the cache, of which this
    /// build found so many things `made`.
    pub(super) fn settle(
        &self,
        answer: &Answer,
        (kept, made): (&Shelf<Disk>, u64),
        cache: &Cache<Disk>,
        pack: &mut Pack,
    ) -> Answer {
        let plain = Screen::plain();
        let live = matches!(answer, Answer::Live { .. });
        let settled = if live { pack.settle(cache.last()).or_raise(|| Error::Write) } else { Ok(()) };
        let swept = self.source.keep.swept(kept, made);
        let safe = settled.is_ok();
        let troubles = settled.err().into_iter().chain(swept);
        let mut short = false;
        let troubles = troubles.map(|trouble| {
            let failure = Failure::of(&trouble);
            short |= failure.full();
            failure.drawn(&plain)
        });
        let troubles: Vec<_> = troubles.collect();
        Answer::Settled { safe, short, trouble: (!troubles.is_empty()).then(|| self.cut(troubles.concat())) }
    }
}
