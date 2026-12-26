use std::fmt;

use strum::VariantArray as _;

use crate::HASH;

/// What one side of a push can do, by the name both know it by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString, strum::VariantArray)]
#[strum(serialize_all = "kebab-case")]
pub enum Able {
    /// To say what became of each change.
    ReportStatus,
    /// To take a branch away.
    DeleteRefs,
    /// To send answers and words for people over one line.
    #[strum(serialize = "side-band-64k")]
    SideBand,
    /// To name an object by how far back it is.
    OfsDelta,
    /// To want packs that stand on their own, so that none can name an object ink lost.
    NoThin,
    /// To say less.
    Quiet,
}

/// All that ink can do, as it says so.
#[derive(Debug, Clone, Copy)]
pub struct Offer;

impl fmt::Display for Offer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Able::VARIANTS.iter().try_for_each(|able| write!(f, "{able} "))?;
        write!(f, "object-format={HASH} agent=ink/{}", env!("CARGO_PKG_VERSION"))
    }
}
