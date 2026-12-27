use std::collections::BTreeMap;

use model::{Address, Called, FileId, Link, Route, Settings};

use crate::assemble::said::Said;
use crate::assemble::section::Sections;
use crate::assemble::text::Text;
use crate::assemble::writing::Placed;

/// What pages are called, for the links to them that say nothing themselves.
pub struct Names {
    /// Where the site is.
    address: Address,
    titles: BTreeMap<Route, Called>,
}

impl Names {
    /// Those of the writings, the sections and the home page of a site.
    pub fn new(settings: &Settings, placed: &[Placed], sections: &Sections, home: Option<&Text<FileId>>) -> Self {
        let called = |route: &Route, text: &str, lang| (route.clone(), Called { text: text.to_owned(), lang });
        let ours = || settings.lang.clone();
        let home = home.and_then(|home| home.title.as_deref()).unwrap_or(&settings.title);
        let writings =
            placed.iter().map(|writing| called(&writing.route, &writing.title, writing.lang(sections, settings)));
        let sections =
            sections.iter().map(|section| called(&section.route, &section.title, section.lang.clone().or_else(ours)));
        let titles = writings.chain(sections).chain([called(&Route::home(), home, ours())]).collect();
        Self { address: settings.address.clone(), titles }
    }

    /// What a link in `text` is called to who hears it: the title of the page or the heading it leads to, or its address
    /// when that has none. `None` when it leads nowhere.
    pub(super) fn of(&self, link: &Link, text: &Said) -> Option<Called> {
        let text = match link {
            Link::Route(route, _) => match self.titles.get(route) {
                Some(title) => return Some(title.clone()),
                None => Address::spoken(self.address.at(route).as_str()),
            },
            Link::Web(url) => Address::spoken(url.as_str()),
            Link::Anchor(anchor) => {
                let heading = text.doc.heading(anchor).filter(|heading| !heading.trim().is_empty());
                heading.unwrap_or_else(|| anchor.to_string())
            }
            Link::Album(_) | Link::Gone => return None,
        };
        Some(Called { text, lang: None })
    }
}
