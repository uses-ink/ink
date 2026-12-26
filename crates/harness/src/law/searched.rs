use model::Route;

use super::{Breach, Law, View};

/// What a search finds is a page of the site that its sitemap lists, and nothing else.
#[derive(Debug, Clone, Copy, Default)]
pub struct Searched;

impl Searched {
    const SITEMAP: &'static str = "/sitemap.xml";

    /// Whether the site shows a page there, to everyone.
    fn open(view: &View<'_>, route: &Route) -> bool {
        let listed = view.lists().find(|(list, _)| *list == Self::SITEMAP).and_then(|(_, urls)| urls.as_ref().ok());
        let listed = listed.is_some_and(|urls| urls.iter().any(|url| view.own(url).as_deref() == Some(route.href())));
        listed && view.artifacts.get(route).is_some_and(|artifact| artifact.page)
    }
}

impl Law for Searched {
    const NAME: &'static str = "searched";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let pages = view.artifacts.findable.iter().flat_map(|findable| findable.pages.keys());
        let hidden = pages.filter(|route| !Self::open(view, route));
        hidden
            .map(|route| Breach::of::<Self>(route.href(), "a search finds it, and the site does not list it"))
            .collect()
    }
}
