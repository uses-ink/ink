//! Pictures drawn twice, for a light page and for a dark one.

use std::collections::BTreeMap;

use model::{Path, Picture, Route};

use crate::classify::Class;

/// Gives each picture the one that stands in for it in the dark, when one was sent beside it: the one in the same
/// home, or else the one for everyone. `homes` says where each picture is.
pub fn pair(pictures: &mut [Picture], homes: &[Option<Route>]) {
    let dark: BTreeMap<(Path, Option<&Route>), Route> = pictures
        .iter()
        .zip(homes)
        .filter_map(|(picture, home)| Some(((Class::light(&picture.source)?, home.as_ref()), picture.route.clone())))
        .collect();
    for (picture, home) in pictures.iter_mut().zip(homes) {
        let at = |home| dark.get(&(picture.source.clone(), home)).cloned();
        picture.dark = at(home.as_ref()).or_else(|| at(None));
    }
}
