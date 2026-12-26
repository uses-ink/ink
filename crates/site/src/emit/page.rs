mod around;
mod body;
mod contents;
mod end;
mod entry;
mod frame;
mod graph;
mod id;
mod list;
mod meta;
mod micro;
mod missing;
mod near;
mod search;
mod tag;
mod when;

use look::structure;
use model::{Artifacts, Emit, Failed, Lang, Media, Report, Route, Section, Site, Tag, Writing};
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};
use unspliced::html;

use super::flow::{Flow, Voice};
use super::words::Words;

pub use around::Around;
pub use body::{Body, Command};
pub use contents::Contents;
use entry::{Entries, Entry};
use frame::Frame;
use id::Part;
pub use id::Scope;
use list::Page;
pub use meta::Reply;
use meta::{Meta, Tagged};
pub use missing::Missing;
use near::Near;
pub use search::Search;
pub use tag::Tags;

/// A language as an attribute has it.
pub(super) fn tag_of(lang: Option<&Lang>) -> Option<unspliced::Lang<'_>> {
    lang.and_then(|lang| unspliced::Lang::checked(lang.as_str()).ok())
}

/// The home page: what the readme says, then the posts.
#[derive(Debug, Clone, Copy, Default)]
pub struct Home;

/// A page for every writing and every section.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pages;

impl Emit for Home {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let home = &site.home;
        let title = home.title.as_deref();
        let lang = site.settings.lang.as_ref();
        let words = Words::of(lang);
        for page in Page::all(site, &home.posts, home.look, lang) {
            let first = page.first();
            let named = page.title(words.posts);
            let named = named.as_str();
            let main = html! {
                @if !first { article { h1 { (Voice::of(lang).ink(words, named)) } } }
                @if first && (title.is_some() || home.intro.is_some()) {
                    div.structure::INTRO {
                        @if let Some(title) = title { h1 dir=[Flow::of(lang).turn([title])] { (title) } }
                        @if let Some(intro) = &home.intro { (Body::new(intro, site, home.look, Scope::Main)) }
                    }
                }
                (page)
                @if first && !home.list.is_empty() {
                    @let (said, within) = Voice::of(lang).labelled(words);
                    nav lang=[said] aria-label=(words.sections) { (Entries(home.list.iter().map(Entry::of).collect(), within)) }
                }
            };
            let blank = first && title.is_none() && home.intro.is_none() && home.list.is_empty() && page.empty();
            let main = html! {
                @if blank { article { p { (Voice::of(lang).ink(words, words.empty)) } } }
                (main)
            };
            let frame = Frame {
                title: (!first).then_some(named),
                description: home.description.as_deref(),
                look: home.look,
                image: site.preview(home.image.as_ref(), home.intro.as_deref()),
                doc: home.intro.as_deref(),
                ..Frame::of(site, page.route())
            };
            out.page(page.route().clone(), frame.page(main))?;
        }
        Ok(())
    }
}

impl Emit for Pages {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let near = Near::all(site);
        let writings: Vec<_> = site.writings.iter().zip(near).collect();
        // Some at once and not all: a site too large is not drawn to its end first.
        for some in writings.chunks(Self::ONCE) {
            let drawn = some.par_iter().map(|(writing, near)| Self::writing(site, writing, *near, false));
            for ((writing, _), html) in some.iter().zip(drawn.collect::<Vec<_>>()) {
                out.page(writing.route.clone(), html)?;
            }
        }
        for draft in &site.drafts {
            let html = Self::writing(site, draft, Near::default(), true);
            out.shut(draft.route.clone(), Media::Html, html.into_bytes())?;
        }
        for section in &site.sections {
            for page in Page::all(site, &section.writings, section.look, section.lang.as_ref()) {
                out.page(page.route().clone(), Self::section(site, section, page))?;
            }
        }
        Ok(())
    }
}

impl Pages {
    /// Words an adult reads in a minute.
    const PACE: usize = 220;
    /// How many pages are drawn before they are added to the site.
    const ONCE: usize = 256;

    fn section(site: &Site, section: &Section, page: Page<'_>) -> String {
        let title = page.title(&section.title);
        let (first, title) = (page.first(), title.as_str());
        let summary = section.intro.as_ref().and_then(|intro| intro.summary());
        let frame = Frame {
            title: Some(title),
            description: section.description.as_deref().or(summary.as_deref()),
            look: section.look,
            lang: section.lang.as_ref(),
            image: site.preview(section.image.as_ref(), section.intro.as_deref()),
            doc: section.intro.as_deref(),
            ..Frame::of(site, page.route())
        };
        let children = section.children.iter().filter_map(|id| site.sections.get(id.0));
        let children = children.map(|child| Entry {
            title: &child.title,
            route: &child.route,
            description: child.description.as_deref(),
            lang: child.lang.as_ref(),
        });
        let words = Words::of(section.lang.as_ref());
        let (said, within) = Voice::of(section.lang.as_ref()).labelled(words);
        let children = Entries(children.collect(), within);
        let main = html! {
            article {
                h1 dir=[Flow::of(section.lang.as_ref()).turn([title])] { (title) }
                @if let Some(intro) = section.intro.as_ref().filter(|_| first) {
                    div.structure::INTRO { (Body::new(intro, site, section.look, Scope::Main).speaking(section.lang.as_ref())) }
                }
            }
            @if first && !children.0.is_empty() { nav lang=[said.clone()] aria-label=(words.sections) { (children) } }
            (page)
        };
        frame.page(main)
    }

    fn writing(site: &Site, writing: &Writing, near: Near<'_>, draft: bool) -> String {
        let summary = writing.doc.summary();
        let frame = Frame {
            title: Some(&writing.title),
            description: writing.description.as_deref().or(summary.as_deref()),
            look: writing.look,
            lang: writing.lang.as_ref(),
            article: true,
            published: writing.date(),
            updated: writing.updated,
            image: site.preview(writing.image.as_ref(), Some(&writing.doc)),
            doc: Some(&writing.doc),
            hidden: draft,
            ..Frame::of(site, &writing.route)
        };
        let words = Words::of(writing.lang.as_ref());
        let voice = Voice::of(writing.lang.as_ref());
        let minutes = (words.minutes)(writing.doc.words().div_ceil(Self::PACE).max(1));
        let written = |d: jiff::civil::Date| (d.to_string(), words.day(d));
        let (date, updated) = (writing.date().map(written), writing.updated.map(written));
        let tags: Vec<&Tag> = writing.tags.iter().filter_map(|id| site.tags.get(id.0)).collect();
        let [url, author] = [&writing.route, &Route::home()].map(|route| site.settings.address.at(route));
        let main = html! {
            article class=((!draft).then_some(micro::ENTRY)) {
                h1.micro::NAME dir=[Flow::of(writing.lang.as_ref()).turn([writing.title.as_str()])] { (writing.title.as_str()) }
                (Meta { voice, words, date: date.as_ref(), updated: updated.as_ref(), minutes: &minutes, draft })
                @if let Some(part) = near.part { (part) }
                (Contents::of(writing))
                div.micro::CONTENT id=(Scope::Main.id(Part::Text)) { (Body::new(&writing.doc, site, writing.look, Scope::Main).speaking(writing.lang.as_ref())) }
                (Tagged { voice, words, tags: &tags })
                (Reply { voice, words, to: site.settings.mail(), title: &writing.title })
                @if !draft {
                    data.micro::URL value=(url.as_str()) {}
                    data.micro::AUTHOR value=(author.as_str()) {}
                }
            }
            (near)
        };
        frame.page(main)
    }
}
