mod ledger;
mod licensed;
mod linked;
mod mailed;
mod page;
mod searched;
mod shut;
#[cfg(test)]
mod tests;
mod view;

use std::fmt;

pub use ledger::Ledger;
pub use licensed::Licensed;
pub use linked::Linked;
pub use mailed::Mailed;
pub use page::{Anchors, Formulas, Head, Ids, Inert, Links};
pub use searched::Searched;
pub use shut::Shut;
pub use view::{Folder, View};

/// Something every build must keep. Laws compose as tuples, so a case checks a set statically:
/// `(Links, Anchors)`; `()` checks nothing.
pub trait Law {
    /// What a breach of it is called.
    const NAME: &'static str;

    /// Every breach of it in one build.
    fn breaches(&self, view: &View<'_>) -> Vec<Breach>;

    /// Whether a case keeping it also builds a second time to prove builds are deterministic and a
    /// rebuild through the cache equals a build from nothing.
    fn rebuilds(&self) -> bool {
        true
    }
}

/// The laws every case keeps unless it says otherwise.
pub type Laws = (Links, Anchors, Inert, Head, Ids, Formulas, Ledger, Licensed, Mailed, Linked, Shut, Searched);

/// One broken law, where, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breach {
    /// The law's name.
    pub law: &'static str,
    /// The route or file it broke at.
    pub place: String,
    /// What was found.
    pub detail: String,
}

impl Breach {
    /// A breach of `L` at `place`.
    #[must_use]
    pub fn of<L: Law>(place: impl Into<String>, detail: impl Into<String>) -> Self {
        Self { law: L::NAME, place: place.into(), detail: detail.into() }
    }
}

impl Law for () {
    const NAME: &'static str = "none";

    fn breaches(&self, _view: &View<'_>) -> Vec<Breach> {
        Vec::new()
    }

    fn rebuilds(&self) -> bool {
        false
    }
}

macro_rules! tuple {
    ($($name:ident),+) => {
        impl<$($name: Law),+> Law for ($($name,)+) {
            const NAME: &'static str = "all";

            #[expect(non_snake_case, reason = "the tuple's type names double as its bindings")]
            fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
                let ($($name,)+) = self;
                let mut all = Vec::new();
                $(all.extend($name.breaches(view));)+
                all
            }
        }
    };
}

tuple!(A);
tuple!(A, B);
tuple!(A, B, C);
tuple!(A, B, C, D);
tuple!(A, B, C, D, E);
tuple!(A, B, C, D, E, F);
tuple!(A, B, C, D, E, F, G);
tuple!(A, B, C, D, E, F, G, H);
tuple!(A, B, C, D, E, F, G, H, I);
tuple!(A, B, C, D, E, F, G, H, I, J);
tuple!(A, B, C, D, E, F, G, H, I, J, K);
tuple!(A, B, C, D, E, F, G, H, I, J, K, L);

impl fmt::Display for Breach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "  {} at {}: {}", self.law, self.place, self.detail)
    }
}
