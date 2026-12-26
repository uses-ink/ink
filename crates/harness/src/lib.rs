//! Test cases for ink, written as folders: build them through the real reader, check what came out, and
//! let every build prove the laws every site must keep.
#![expect(clippy::panic, reason = "a harness reports a failed check by panicking, as libtest expects")]
#![expect(
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    reason = "checks are called for their panic; returning the check only lets a test chain the next"
)]

mod arbitrary;
mod case;
mod law;
mod outcome;
mod picture;
mod script;

pub use arbitrary::{Folders, Sent};
pub use case::{Case, Plan};
pub use law::{
    Anchors, Breach, Folder, Formulas, Head, Ids, Inert, Law, Laws, Ledger, Linked, Links, Mailed, Searched, Shut, View,
};
pub use outcome::{FileCheck, Found, Item, Outcome, PageCheck, Refusal};
pub use picture::Png;
pub use script::Script;
