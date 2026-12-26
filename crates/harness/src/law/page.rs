use std::collections::{BTreeMap, BTreeSet};

use scraper::Selector;

use super::{Breach, Law, View};

/// Every link, picture and copy on the site, and every line of its feeds and sitemap, leads to a file the site holds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Links;

/// Every `#anchor` leads to an element with that id on the page it names.
#[derive(Debug, Clone, Copy, Default)]
pub struct Anchors;

/// No page or drawing runs anything: no script or embed, no `on…` handler, no inline style, no `javascript:` URL.
#[derive(Debug, Clone, Copy, Default)]
pub struct Inert;

/// Every page has a title, a charset, a canonical address and, unless it only redirects, a viewport.
#[derive(Debug, Clone, Copy, Default)]
pub struct Head;

/// No id appears twice on a page.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ids;

/// Every fraction, root and script holds as many parts as it takes, or a browser shows the formula as broken.
#[derive(Debug, Clone, Copy, Default)]
pub struct Formulas;

impl Formulas {
    fn takes(tag: &str) -> Option<usize> {
        match tag {
            "mfrac" | "mroot" | "msub" | "msup" | "munder" | "mover" => Some(2),
            "msubsup" | "munderover" => Some(3),
            _ => None,
        }
    }
}

impl Law for Formulas {
    const NAME: &'static str = "formulas";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, html) in view.pages() {
            for element in View::elements(html) {
                let tag = element.value().name();
                let held = element.child_elements().count();
                if let Some(takes) = Self::takes(tag).filter(|takes| *takes != held) {
                    breaches.push(Breach::of::<Self>(route, format!("a <{tag}> of {held} parts, not {takes}")));
                }
            }
        }
        breaches
    }
}

impl Law for Links {
    const NAME: &'static str = "links";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, html) in view.pages() {
            for (attribute, url) in View::urls(html) {
                if view.lost(&url) {
                    breaches.push(Breach::of::<Self>(route, format!("{attribute} {url} leads to no file of the site")));
                }
            }
        }
        for (route, urls) in view.lists() {
            match urls {
                Ok(urls) => breaches.extend(
                    urls.iter()
                        .filter(|url| view.lost(url))
                        .map(|url| Breach::of::<Self>(route, format!("{url} leads to no file of the site"))),
                ),
                Err(error) => breaches.push(Breach::of::<Self>(route, format!("cannot be read: {error}"))),
            }
        }
        breaches
    }
}

impl Law for Anchors {
    const NAME: &'static str = "anchors";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let ids: BTreeMap<&str, BTreeSet<&str>> = view
            .pages()
            .map(|(route, html)| (route, View::elements(html).filter_map(|e| e.value().id()).collect()))
            .collect();
        let mut breaches = Vec::new();
        for (route, html) in view.pages() {
            for (_, url) in View::urls(html) {
                let Some((path, anchor)) = url.split_once('#').filter(|(_, anchor)| !anchor.is_empty()) else {
                    continue;
                };
                let own = view.own(path);
                let target = if path.is_empty() { route } else { own.as_deref().unwrap_or(path) };
                if ids.get(target).is_some_and(|found| !found.contains(anchor)) {
                    breaches.push(Breach::of::<Self>(route, format!("#{anchor} names no element on {target}")));
                }
            }
        }
        breaches
    }
}

impl Law for Inert {
    const NAME: &'static str = "inert";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, html) in view.pages().chain(view.drawings()) {
            for element in View::elements(html) {
                let tag = element.value().name();
                if matches!(tag, "script" | "iframe" | "object" | "embed" | "foreignObject") {
                    breaches.push(Breach::of::<Self>(route, format!("a <{tag}>")));
                }
                for (name, value) in element.value().attrs() {
                    if name.starts_with("on") || name == "style" {
                        breaches.push(Breach::of::<Self>(route, format!("{name}= on <{tag}>")));
                    }
                    if View::scheme(value).is_some_and(|scheme| scheme == "javascript") {
                        breaches.push(Breach::of::<Self>(route, format!("a javascript: {name} on <{tag}>")));
                    }
                }
            }
            let refreshes = View::urls(html).into_iter().filter(|(attribute, _)| *attribute == "refresh");
            let scripts = refreshes.filter(|(_, url)| View::scheme(url).is_some_and(|scheme| scheme == "javascript"));
            breaches.extend(scripts.map(|(_, url)| Breach::of::<Self>(route, format!("a refresh to {url}"))));
        }
        breaches
    }
}

impl Law for Head {
    const NAME: &'static str = "head";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let wants = [("title", "head > title"), ("charset", "meta[charset]"), ("canonical", "link[rel=canonical]")];
        let mut breaches = Vec::new();
        for (route, html) in view.pages() {
            let has = |css: &str| Selector::parse(css).is_ok_and(|s| html.select(&s).next().is_some());
            let mut missing: Vec<&str> = wants.iter().filter(|(_, css)| !has(css)).map(|(what, _)| *what).collect();
            if !has("meta[http-equiv=refresh]") && !has("meta[name=viewport]") {
                missing.push("viewport");
            }
            let canonical = View::elements(html).filter(|e| e.value().attr("rel") == Some("canonical"));
            let mut addresses = canonical.filter_map(|e| e.value().attr("href"));
            if addresses.any(|address| View::scheme(address).is_none()) {
                missing.push("whole address in its canonical link");
            }
            breaches.extend(missing.into_iter().map(|what| Breach::of::<Self>(route, format!("no {what}"))));
        }
        breaches
    }
}

impl Law for Ids {
    const NAME: &'static str = "ids";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, html) in view.pages() {
            let mut seen = BTreeSet::new();
            for id in View::elements(html).filter_map(|e| e.value().id()) {
                if !seen.insert(id) {
                    breaches.push(Breach::of::<Self>(route, format!("id {id} twice")));
                }
            }
        }
        breaches
    }
}
