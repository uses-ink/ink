use std::collections::BTreeSet;
use std::sync::Arc;

use model::{Anchor, Link, Route};

use crate::assemble::said::Said;

/// The anchors of one page.
#[derive(Default)]
pub(super) struct Anchors {
    /// The one its title would have, which is the top of the page.
    pub(super) top: Option<Anchor>,
    pub(super) inside: Arc<BTreeSet<Anchor>>,
}

impl Anchors {
    pub(super) fn of(title: Option<&str>, text: &Said) -> Self {
        Self { top: title.map(Anchor::from_text), inside: Arc::clone(&text.anchors) }
    }

    /// The link to `anchor` on this page, which lives at `route`; `None` when the page has no such anchor.
    pub(super) fn link(&self, route: &Route, anchor: &Anchor) -> Option<Link> {
        if self.inside.contains(anchor) {
            return Some(Link::Route(route.clone(), Some(anchor.clone())));
        }
        (self.top.as_ref() == Some(anchor)).then(|| Link::Route(route.clone(), None))
    }
}
