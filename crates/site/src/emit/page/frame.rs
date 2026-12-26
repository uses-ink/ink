use jiff::civil::Date;
use look::{Font, Script, structure};
use model::{Card, Lang, Look, Picture, Prose, Route, Site};
use unspliced::keyword::{AriaCurrent, Dir};
use unspliced::{Class, Raw, Render, html};

use super::body::Body;
use super::graph::{Graph, Shown};
use super::id::Scope;
use super::{Missing, micro, tag_of};
use crate::emit::flow::{Flow, Voice};
use crate::emit::words::Words;
use crate::emit::{Feed, Styles};

/// What every page shares: the head, the header with the site's name and menu, the footer.
#[derive(Clone, Copy)]
pub struct Frame<'a> {
    /// The site.
    pub site: &'a Site,
    /// Where the page lives.
    pub route: &'a Route,
    /// The page's own title; the home page has none.
    pub title: Option<&'a str>,
    /// One sentence about the page.
    pub description: Option<&'a str>,
    /// The picture to show beside a link to it; without one its card is, if it has that.
    pub image: Option<&'a Picture>,
    /// The text of the page, which may say what that picture shows.
    pub doc: Option<&'a Prose>,
    /// Whether it is a post or a page, and no list of them.
    pub article: bool,
    /// The page's look.
    pub look: Look,
    /// The language it is in.
    pub lang: Option<&'a Lang>,
    /// The day it came out, for a post.
    pub published: Option<Date>,
    /// The day its writer says it last changed.
    pub updated: Option<Date>,
    /// Whether search engines are asked to say nothing of it.
    pub hidden: bool,
}

impl<'a> Frame<'a> {
    /// The frame of a page with no title or description of its own, in the site's look and language.
    pub fn of(site: &'a Site, route: &'a Route) -> Self {
        let (look, lang) = (site.settings.look, site.settings.lang.as_ref());
        let (title, description, image, published, updated) = (None, None, None, None, None);
        let (article, doc, hidden) = (false, None, false);
        Self { site, route, title, description, image, doc, article, look, lang, published, updated, hidden }
    }

    /// The whole document around `main`.
    pub fn page(self, main: impl Render) -> String {
        let site = self.site;
        let settings = &site.settings;
        let name = settings.title.as_str();
        let full = self.title.map_or_else(|| name.to_owned(), |title| format!("{title} | {name}"));
        let description = self.description.or(settings.description.as_deref());
        let canonical = settings.address.at(self.route);
        let public = !self.hidden && *self.route != Missing::route();
        let printed = public.then(|| canonical.to_string());
        let card = || {
            site.cards.get(self.route).map(|card| (&card.route, Some(Card::SIZE).map(|(w, h)| (w.into(), h.into()))))
        };
        let image = self.image.map(|picture| (&picture.route, picture.size)).or_else(card);
        // A card shows the title, so that is what it says.
        let said = match self.image {
            Some(picture) => self.doc.and_then(|doc| doc.alt(&picture.route)),
            None => Some(self.title.unwrap_or(name)),
        };
        let picture = image.map(|(route, size)| Shown { url: settings.address.at(route).to_string(), size, said });
        let feed = &Feed::route(site);
        let (structure_sheet, look_sheet) = (Styles::structure(), Styles::look(self.look));
        let user_sheet = site.style.as_ref().map(|_| Styles::user());
        let author = settings.author.as_deref();
        // The home page may list them itself.
        let menu = site.home.menu.iter().filter(|_| site.home.list.is_empty() || *self.route != Route::home());
        let menu: Vec<_> = menu.collect();
        let look = self.look;
        // The site's name heads its home page, unless the readme has a title of its own.
        let (home, first) = (Route::home(), self.title.is_none() && site.home.title.is_none());
        let footer = site.footer.as_ref();
        let credit = settings.credit.as_ref().map(|ink| ink.at(&Route::home()));
        let whose = (*self.route == home).then_some(micro::CARD);
        // Other pages of a writer are looked for at the address they give, their home.
        let me = settings.me.iter().filter(|_| whose.is_some());
        let me: Vec<_> = me.collect();
        let mentions = settings.mentions.as_ref().filter(|_| public);
        // What is the site's on a page in another language says which it is in, and which way that reads. A site that
        // names none speaks as ink does, in English.
        let site_lang = settings.lang.as_ref();
        let (here, page) = (Voice::of(site_lang), Flow::of(self.lang));
        let apart = site_lang != self.lang;
        let ours = apart.then(|| tag_of(site_lang).unwrap_or(unspliced::Lang::new("en")));
        let turn = (here.flow != page).then(|| here.flow.dir());
        let words = Words::of(site_lang);
        let graph = Graph {
            title: self.title.unwrap_or(name),
            site: name,
            article: self.article,
            url: canonical.to_string(),
            description,
            published: self.published,
            updated: self.updated,
            picture,
        };
        let (menu_lang, listed) = here.labelled(words);
        let body = html! {
            body {
                header.structure::TOP lang=[ours] dir=[turn] {
                    @if first { h1.structure::NAME { a class=(whose) href=(&home) { (here.writer(name, None, name)) } } } @else { a.structure::NAME class=(whose) href=(&home) { (here.writer(name, None, name)) } }
                    @if !menu.is_empty() { nav lang=[menu_lang] aria-label=(words.menu) {
                        @for (title, route) in menu.iter() { a href=(route) aria-current=[(route == self.route).then_some(AriaCurrent::Page)] { (listed.writer(title, None, title.as_str())) } " " }
                    } }
                }
                main { (main) }
                @if footer.is_some() || feed.is_some() || credit.is_some() {
                    footer.structure::END lang=[ours] dir=[turn] {
                        @if let Some(footer) = footer { div { (Body::new(footer, site, look, Scope::Footer)) } }
                        @if feed.is_some() || credit.is_some() { p.structure::BELOW {
                            @if let Some(feed) = feed { a href=(feed) { "rss" } }
                            @if let Some(credit) = &credit { " " a.structure::CREDIT href=(credit) { (here.ink(words, html! { (words.credit) strong { "ink" } })) } }
                        } }
                    }
                }
                @if let Some(address) = &printed { p.structure::PRINTED { (address) } }
            }
        }
        .html();
        let (fonts, letters) = self.fonts(&body);
        let head = html! {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (&full) }
                @if self.hidden { meta name="robots" content="noindex"; }
                @if let Some(description) = description { meta name="description" content=(description); }
                @if let Some(author) = author { meta name="author" content=(author); }
                link rel="canonical" href=(&canonical);
                @if let Some(feed) = feed { link rel="alternate" type="application/atom+xml" title=(name) href=(feed); }
                (Self::icons(site))
                @for page in me.iter() { link rel="me" href=(page); }
                @if let Some(mentions) = mentions { link rel="webmention" href=(mentions); }
                @for font in &fonts { link rel="preload" href=(font) as="font" type="font/woff2" crossorigin="anonymous"; }
                link rel="stylesheet" href=(&structure_sheet);
                link rel="stylesheet" href=(&look_sheet);
                @if let Some(user) = &user_sheet { link rel="stylesheet" href=(user); }
                (graph)
            }
        };
        let tag = tag_of(self.lang);
        let turned = tag.and((page == Flow::Rtl).then_some(Dir::Rtl));
        html! {
            doctype
            html lang=[tag] dir=[turned] class=(letters) { (head) (Raw::trusted(&body)) }
        }
        .html()
    }

    /// The little picture of the site: in a browser's tab, and on a phone's home screen.
    fn icons(site: &Site) -> impl Render {
        let tab = site.icon().map_or_else(Styles::icon, |icon| icon.route.clone());
        let touch = site.touch().map(|icon| icon.route.clone());
        html! {
            link rel="icon" href=(&tab);
            @if let Some(touch) = &touch { link rel="apple-touch-icon" href=(touch); }
        }
    }

    /// The fonts a page with this body needs at once, and the class that has it name no other. The writer's own sheet may
    /// put words into it.
    fn fonts(self, body: &str) -> (Vec<Route>, Option<Class>) {
        let script = Script::of(body).max(self.site.style.as_deref().map_or(Script::English, Script::of));
        let fonts: Vec<Route> = Font::first(self.look, script).map(Styles::font).collect();
        let class = script.class().filter(|_| !fonts.is_empty());
        (fonts, class)
    }
}
