use look::structure;
use model::{Artifacts, Emit, Failed, Report, Route, Site};
use unspliced::html;

use super::frame::Frame;
use super::list::Page;
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// A page for every tag, and one that lists them all.
#[derive(Debug, Clone, Copy, Default)]
pub struct Tags;

impl Emit for Tags {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let lang = site.settings.lang.as_ref();
        let words = Words::of(lang);
        let voice = Voice::of(lang);
        for tag in &site.tags {
            for page in tag.list.iter().flat_map(|list| Page::all(site, list, site.settings.look, lang)) {
                let title = page.title(&tag.name);
                let title = title.as_str();
                let main = html! {
                    article {
                        h1 { (voice.writer(&tag.name, None, title)) }
                        @if let Some(index) = &site.index { p.structure::META { a href=(index) { (voice.ink(words, words.all_tags)) } } }
                    }
                    (page)
                };
                let frame = Frame { title: Some(title), ..Frame::of(site, page.route()) };
                out.page(page.route().clone(), frame.page(main))?;
            }
        }
        site.index.as_ref().map_or(Ok(()), |route| Self::index(site, route, out))
    }
}

impl Tags {
    fn index(site: &Site, route: &Route, out: &mut Artifacts) -> exn::Result<(), Failed> {
        let tags = site.tags.iter().filter_map(|tag| {
            let list = tag.list.as_ref()?;
            Some((tag.name.as_str(), &list.leaves.first()?.route, list.ids().count()))
        });
        let tags: Vec<_> = tags.collect();
        let lang = site.settings.lang.as_ref();
        let (words, voice) = (Words::of(lang), Voice::of(lang));
        let title = words.tags;
        let main = html! {
            article { h1 { (voice.ink(words, title)) } }
            ul.structure::POSTS role="list" {
                @for (name, route, count) in &tags { li { span { (*count) } a href=(route) { (voice.writer(name, None, *name)) } } }
            }
        };
        let html = Frame { title: Some(title), ..Frame::of(site, route) }.page(main);
        out.page(route.clone(), html)
    }
}
