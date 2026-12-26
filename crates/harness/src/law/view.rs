mod folder;

use std::borrow::Cow;
use std::collections::BTreeSet;

use model::{Artifacts, Media, Report, Route};
use quick_xml::events::Event;
use scraper::{ElementRef, Html};

use crate::outcome::Item;

pub use folder::Folder;

/// One build as the laws read it: its files, its report, and its pages parsed once.
pub struct View<'a> {
    /// The files.
    pub artifacts: &'a Artifacts,
    /// The report.
    pub report: &'a Report,
    pages: Vec<(String, Html)>,
    drawings: Vec<(String, Html)>,
    lists: Vec<(String, quick_xml::Result<Vec<String>>)>,
    feeds: Vec<(String, Vec<Item>)>,
    hrefs: BTreeSet<String>,
    folder: Option<Folder>,
}

impl<'a> View<'a> {
    /// The view of one build.
    #[must_use]
    pub fn new(artifacts: &'a Artifacts, report: &'a Report) -> Self {
        // Nobody builds the page a site is searched on: whoever serves the site draws it.
        let search = artifacts.findable.iter().map(|_| Route::search().href().to_owned());
        let hrefs = artifacts.iter().map(|(route, _)| route.href().to_owned()).chain(search).collect();
        let read = |media: Media| {
            let parse = |bytes| Html::parse_document(&String::from_utf8_lossy(bytes));
            let of = artifacts.iter().filter(move |(_, a)| a.media == media);
            of.map(|(route, a)| (route.href().to_owned(), parse(&a.bytes))).collect()
        };
        let lists = artifacts.iter().filter(|(_, a)| matches!(a.media, Media::Atom | Media::Xml));
        let lists = lists.map(|(route, a)| (route.href().to_owned(), Self::listed(&a.bytes))).collect();
        let feeds = artifacts.iter().filter(|(_, a)| a.media == Media::Atom);
        let feeds = feeds.map(|(route, a)| (route.href().to_owned(), Item::all(&String::from_utf8_lossy(&a.bytes))));
        let (pages, drawings, feeds) = (read(Media::Html), read(Media::Svg), feeds.collect());
        Self { artifacts, report, pages, drawings, lists, feeds, hrefs, folder: None }
    }

    /// The same view, of a build of this folder.
    #[must_use]
    pub fn of(mut self, folder: Option<Folder>) -> Self {
        self.folder = folder;
        self
    }

    /// The folder that was built, when the view was told of it.
    #[must_use]
    pub fn folder(&self) -> Option<&Folder> {
        self.folder.as_ref()
    }

    /// Every page, by href.
    pub fn pages(&self) -> impl Iterator<Item = (&str, &Html)> {
        self.pages.iter().map(|(route, html)| (route.as_str(), html))
    }

    /// Every drawing, by href, as a browser reads one that is put in a page.
    pub fn drawings(&self) -> impl Iterator<Item = (&str, &Html)> {
        self.drawings.iter().map(|(route, html)| (route.as_str(), html))
    }

    /// Every feed and sitemap, by href, with the URLs it lists; an error when it is no XML.
    pub fn lists(&self) -> impl Iterator<Item = (&str, &quick_xml::Result<Vec<String>>)> {
        self.lists.iter().map(|(route, urls)| (route.as_str(), urls))
    }

    /// Every feed, by href, with its entries.
    pub fn feeds(&self) -> impl Iterator<Item = (&str, &[Item])> {
        self.feeds.iter().map(|(route, items)| (route.as_str(), items.as_slice()))
    }

    /// The URLs in the `<loc>` of a sitemap and the `<link>` of a feed.
    fn listed(xml: &[u8]) -> quick_xml::Result<Vec<String>> {
        let xml = String::from_utf8_lossy(xml);
        let mut reader = quick_xml::Reader::from_str(&xml);
        let (mut urls, mut within) = (Vec::new(), false);
        loop {
            match reader.read_event()? {
                Event::Eof => return Ok(urls),
                Event::Start(tag) if tag.local_name().as_ref() == "loc" => within = true,
                Event::End(_) => within = false,
                Event::Text(text) if within => urls.push(text.to_string()),
                Event::Start(tag) | Event::Empty(tag) if tag.local_name().as_ref() == "link" => {
                    let href = tag.try_get_attribute("href")?;
                    urls.extend(href.map(|href| href.value.into_owned()));
                }
                _ => {}
            }
        }
    }

    /// Whether a URL leads to a file this site should hold and does not.
    #[must_use]
    pub fn lost(&self, url: &str) -> bool {
        self.own(url).is_some_and(|path| !self.holds(&path))
    }

    /// The path a URL has on this site, whether it names the site or not; `None` when it leads elsewhere, or
    /// nowhere but down the page. The front page says where the site is.
    pub fn own<'u>(&self, url: &'u str) -> Option<Cow<'u, str>> {
        let path = url.split('#').next().unwrap_or_default();
        if path.is_empty() || path.starts_with("//") {
            return None;
        }
        let Ok(url) = url::Url::parse(path) else { return Some(path.into()) };
        let home = self.pages().find(|(route, _)| *route == "/").map(|(_, html)| Self::elements(html));
        let mut links = home.into_iter().flatten().filter(|e| e.value().attr("rel") == Some("canonical"));
        let home = links.find_map(|e| url::Url::parse(e.value().attr("href")?).ok())?;
        (home.origin() == url.origin()).then(|| url.path().to_owned().into())
    }

    /// Whether the site holds a file at this href.
    #[must_use]
    pub fn holds(&self, href: &str) -> bool {
        self.hrefs.contains(href)
    }

    /// Every element of a page; what a `<template>` holds is not on the page.
    pub fn elements(html: &Html) -> impl Iterator<Item = ElementRef<'_>> {
        let inert = |e: &ElementRef<'_>| {
            e.ancestors().filter_map(ElementRef::wrap).any(|above| above.value().name() == "template")
        };
        html.root_element().descendants().filter_map(ElementRef::wrap).filter(move |e| !inert(e))
    }

    /// The scheme of a URL as a browser reads it; `None` when it has none of its own.
    #[must_use]
    pub fn scheme(url: &str) -> Option<String> {
        url::Url::parse(url).ok().map(|url| url.scheme().to_owned())
    }

    /// The URLs of a `srcset`: each runs to whitespace, so it may hold commas; its descriptor runs to the
    /// next comma.
    fn candidates(srcset: &str) -> Vec<String> {
        let mut urls = Vec::new();
        let mut rest = srcset;
        loop {
            rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
            if rest.is_empty() {
                return urls;
            }
            let (url, after) = rest.split_once(|c: char| c.is_ascii_whitespace()).unwrap_or((rest, ""));
            urls.push(url.trim_end_matches(',').to_owned());
            rest = if url.ends_with(',') { after } else { after.split_once(',').map_or("", |(_, next)| next) };
        }
    }

    /// The URL a `<meta http-equiv=refresh>` leads to: `0; url=/new/`, the name in any case, quotes allowed.
    fn refresh(content: &str) -> Option<String> {
        let (_, target) = content.split_once([';', ','])?;
        let target = target.trim_start();
        let named = target.get(..3).filter(|name| name.eq_ignore_ascii_case("url")).and_then(|_| target.get(3..));
        let url = named.and_then(|rest| rest.trim_start().strip_prefix('=')).unwrap_or(target).trim();
        let quote = url.chars().next().filter(|c| matches!(c, '"' | '\''));
        let url = quote.map_or(url, |q| url.trim_start_matches(q).split(q).next().unwrap_or_default());
        Some(url.to_owned())
    }

    /// Every URL a page points at through an attribute, with the attribute's name.
    #[must_use]
    pub fn urls(html: &Html) -> Vec<(&'static str, String)> {
        let mut urls = Vec::new();
        for element in Self::elements(html) {
            for (name, value) in element.value().attrs() {
                match name {
                    "href" => urls.push(("href", value.trim().to_owned())),
                    "src" => urls.push(("src", value.trim().to_owned())),
                    "srcset" => urls.extend(Self::candidates(value).into_iter().map(|u| ("srcset", u))),
                    "content"
                        if element.value().attr("http-equiv").is_some_and(|h| h.eq_ignore_ascii_case("refresh")) =>
                    {
                        urls.extend(Self::refresh(value).map(|u| ("refresh", u)));
                    }
                    _ => {}
                }
            }
        }
        urls
    }
}
