//! Pictures drawn twice, for a light page and for a dark one.

use std::collections::BTreeMap;

use model::{Path, Picture, Route};

use crate::classify::Class;

/// Gives each picture the one that stands in for it in the dark, when one was sent beside it.
pub fn pair(pictures: &mut [Picture]) {
    let dark: BTreeMap<Path, Route> =
        pictures.iter().filter_map(|picture| Some((Class::light(&picture.source)?, picture.route.clone()))).collect();
    for picture in pictures {
        picture.dark = dark.get(&picture.source).cloned();
    }
}
