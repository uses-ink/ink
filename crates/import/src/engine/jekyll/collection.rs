use model::{Path, Place};

use crate::front::Front;
use crate::stand::Stand;

/// Where a file of a collection goes, whose name begins with `_` in the folder and not in addresses.
pub fn stand(rest: &Path, front: Option<&Front>, name: &str, named: bool) -> Option<Stand> {
    let to = if named { Place::At(name.parse().ok()?) } else { Place::Root }.under(rest);
    let Some(_) = front else { return Some(Stand::at(to)) };
    let stand = Stand::at(to.sibling(&format!("{}.md", to.stem()))?).among(name);
    Some(if named { stand.dated() } else { stand })
}
