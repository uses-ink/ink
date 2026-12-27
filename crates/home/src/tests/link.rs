use std::collections::{BTreeMap, BTreeSet};

use model::{Artifacts, Media, Route};

use super::{built, each, other, page};
use crate::shell::SOURCE;

/// What leads nowhere, page by page.
fn lost(site: &Artifacts, domain: &str) -> Vec<String> {
    let pages: Vec<_> = site.iter().filter(|(_, file)| file.media == Media::Html).map(|(route, _)| route).collect();
    let ids: BTreeMap<&Route, BTreeSet<String>> = pages
        .iter()
        .map(|route| (*route, each(&page(site, route), "[id]", "id").into_iter().map(str::to_owned).collect()))
        .collect();
    let has = |route: &Route, id: &str| ids.get(route).is_some_and(|ids| ids.contains(id));
    let there = |from: &Route, link: &str| {
        // The one place that is not ours, and the downloads there.
        if link.strip_prefix(SOURCE).is_some_and(|rest| ["", "/releases"].contains(&rest)) {
            return true;
        }
        let (path, part) = link.split_once('#').map_or((link, None), |(path, part)| (path, Some(part)));
        let path = path.strip_prefix(domain).unwrap_or(path);
        let to = if path.is_empty() { Some(from.clone()) } else { Route::asked(path) };
        to.is_some_and(|to| site.get(&to).is_some() && part.is_none_or(|part| has(&to, part)))
    };
    let mut lost = Vec::new();
    for route in &pages {
        let page = page(site, route);
        for (css, name) in [("a", "href"), ("link:not([rel=canonical])", "href"), ("script", "src")] {
            let links = each(&page, css, name).into_iter().filter(|link| !there(route, link));
            lost.extend(links.map(|link| format!("{route}: {link}")));
        }
        let labels = each(&page, "label[for]", "for").into_iter().filter(|id| !has(route, id));
        lost.extend(labels.map(|id| format!("{route}: a label for {id}")));
    }
    lost
}

#[test]
fn every_link_label_and_file_of_inks_own_pages_is_there() {
    assert_eq!(lost(&built(), "https://uses.ink"), [""; 0]);
    assert_eq!(lost(&other(), "http://ink.test"), [""; 0]);
}

#[test]
fn a_link_into_a_page_that_has_no_such_part_is_found() {
    assert!(!lost(&built(), "https://elsewhere.ink").is_empty(), "links to another server are not ours");
}

#[test]
fn no_page_has_an_id_twice() {
    let site = built();
    for (route, _) in site.iter().filter(|(_, file)| file.media == Media::Html) {
        let page = page(&site, route);
        let all = each(&page, "[id]", "id");
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), all.len(), "{route}: {all:?}");
    }
}
