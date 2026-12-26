//! Where a picture or file goes, by who it is for.

use model::{Diagnostic, Fate, Kind, Problem, Route};

/// Where a picture or file goes: under each draft that holds it, or `None` alone, for everyone.
pub type Homes = Vec<Option<Route>>;

/// The address of the file at `route` in its `home`.
pub fn held(home: Option<&Route>, route: &Route) -> Route {
    home.map_or_else(|| route.clone(), |draft| draft.holding(route))
}

/// What became of a file of this kind that is at its `homes`, its address for everyone being `route`.
pub fn fate(kind: Kind, homes: &[Option<Route>], route: &Route) -> Fate {
    match homes.first() {
        Some(Some(draft)) => Fate::Shut(kind, Some(draft.holding(route))),
        _ => Fate::Published(kind, route.clone()),
    }
}

/// What is noted of a file that has these `homes`: that each draft has one of its own, where there are several.
pub fn several(homes: &[Option<Route>]) -> Option<Diagnostic> {
    (homes.len() > 1).then(|| Problem::FileDrafts(homes.len()).into())
}
