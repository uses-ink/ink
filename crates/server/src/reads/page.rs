use model::Route;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, serde_as};

/// An address on the site, as it is written down.
#[serde_as]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Page(#[serde_as(as = "DisplayFromStr")] pub Route);

impl Page {
    /// None when it is longer than any address of a site.
    pub(super) fn read(route: Route) -> Option<Self> {
        (route.as_str().len() <= Route::LONGEST).then_some(Self(route))
    }
}
