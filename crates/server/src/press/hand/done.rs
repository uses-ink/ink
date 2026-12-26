use jiff::{RoundMode, Timestamp, TimestampRound, Unit};
use model::{Answer, Filing, Sole, Wants};

use crate::error::Error;

/// How a build went.
#[derive(Debug)]
pub struct Done {
    /// Its report.
    pub report: String,
    /// Whether the site was built; if not, the report says what in the folder prevented it.
    pub live: bool,
    /// The one file it was about, if it was one.
    pub sole: Option<Sole>,
    /// What became of each file, when that was asked for.
    pub files: Filing,
    /// When the next post that waits is due.
    pub next: Option<Timestamp>,
    /// The pictures that wait for their smaller copies.
    pub wants: Wants,
}

impl Done {
    /// Every zone there is starts its days at a quarter of an hour of the world's clock: no post is late, and no site has
    /// itself built again more often than that.
    const QUARTER: i64 = 15;

    /// What an answer to an order of `now` says of its build.
    ///
    /// # Errors
    /// When it is not the answer of a build.
    pub(in crate::press) fn of(answer: Answer, now: Timestamp) -> exn::Result<Self, Error> {
        match answer {
            Answer::Live { report, sole, files, next, wants } => {
                // One that names a day that is past would be built again at once, and before all others.
                let next = next.filter(|next| *next > now).and_then(Self::quarter);
                Ok(Self { report, live: true, sole, files, next, wants })
            }
            Answer::Refused { report, files } => {
                let wants = Wants::default();
                Ok(Self { report, live: false, sole: None, files, next: None, wants })
            }
            Answer::Full => Err(Error::Full.into()),
            Answer::Settled { .. } => Err(Error::Crash.into()),
        }
    }

    /// The quarter of an hour that begins then, or the first after; `None` past the end of time.
    fn quarter(when: Timestamp) -> Option<Timestamp> {
        let round = TimestampRound::new().smallest(Unit::Minute).increment(Self::QUARTER).mode(RoundMode::Ceil);
        when.round(round).ok()
    }
}
