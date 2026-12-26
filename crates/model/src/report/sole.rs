use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

use crate::{Path, Route};

/// What became of the one file that was sent.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sole {
    /// It is here.
    At(#[serde_as(as = "DisplayFromStr")] Route),
    /// It is a draft, at an address few know.
    Draft(#[serde_as(as = "DisplayFromStr")] Route),
    /// It is not on the site.
    Off(#[serde_as(as = "DisplayFromStr")] Path),
    /// It is a private key, which is not to be sent again.
    Key(#[serde_as(as = "DisplayFromStr")] Path),
}
