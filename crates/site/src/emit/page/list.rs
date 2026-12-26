use look::{Sheets, structure};
use model::{Lang, List, Look, Route, Site, Writing, WritingId};
use unspliced::image::Sizes;
use unspliced::{Render, Renderable, Url, html};

use super::body::Tile;
use super::entry::{Entries, Entry};
use super::id::{Part, Scope};
use super::when::When;
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// One page of a list, with the way to those before and after it. Dated writings are grouped by year, newest first,
/// then come the others.
#[derive(Clone, Copy)]
pub struct Page<'a> {
    site: &'a Site,
    list: &'a List,
    look: Look,
    /// The language of the list, which may not be that of all in it.
    lang: Option<&'a Lang>,
    ids: &'a [WritingId],
    route: &'a Route,
    /// Its place among them, from 0.
    at: usize,
}

impl<'a> Page<'a> {
    /// Every page of a list.
    pub fn all(site: &'a Site, list: &'a List, look: Look, lang: Option<&'a Lang>) -> impl Iterator<Item = Self> {
        let leaves = list.leaves.iter().enumerate();
        leaves.map(move |(at, leaf)| Self { site, list, look, lang, ids: &leaf.ids, route: &leaf.route, at })
    }

    /// Where it lives.
    pub fn route(self) -> &'a Route {
        self.route
    }

    /// Whether nothing is on it.
    pub fn empty(self) -> bool {
        self.ids.is_empty()
    }

    /// Whether the list starts here.
    pub fn first(self) -> bool {
        self.at == 0
    }

    /// The title of this page of a list that is called `name`.
    pub fn title(self, name: &str) -> String {
        if self.first() { name.to_owned() } else { (Words::of(self.lang).titled)(name, self.at + 1) }
    }

    /// Every year of the list, newest first, with the page it begins on; none while there is no choice to make,
    /// with one year or all on one page.
    fn years(self) -> Vec<(i16, &'a Route)> {
        let mut years: Vec<(i16, &Route)> = Vec::new();
        for leaf in self.list.leaves.iter().filter(|_| self.list.leaves.len() > 1) {
            let writings = leaf.ids.iter().filter_map(|id| self.site.writings.get(id.0));
            for date in writings.filter_map(Writing::date) {
                if years.last().is_none_or(|(year, _)| *year != date.year()) {
                    years.push((date.year(), &leaf.route));
                }
            }
        }
        if years.len() > 1 { years } else { Vec::new() }
    }

    /// The page before this one and the one after, each with its number.
    fn near(self) -> [Option<(usize, &'a Route)>; 2] {
        let to = |at: Option<usize>| at.and_then(|at| Some((at + 1, &self.list.leaves.get(at)?.route)));
        [to(self.at.checked_sub(1)), to(self.at.checked_add(1))]
    }
}

impl Renderable for Page<'_> {
    fn render_to(&self, out: &mut unspliced::Out<'_>) -> Result<(), unspliced::Halt> {
        let words = Words::of(self.lang);
        let voice = Voice::of(self.lang);
        let writings: Vec<_> = self.ids.iter().filter_map(|id| self.site.writings.get(id.0)).collect();
        let [newer, older] = self.near();
        let index = self.years();
        let mut years: Vec<(i16, Vec<&Writing>)> = Vec::new();
        let mut undated = Vec::new();
        for writing in writings {
            match writing.date() {
                Some(date) => match years.last_mut() {
                    Some((year, group)) if *year == date.year() => group.push(writing),
                    _ => years.push((date.year(), vec![writing])),
                },
                None => undated.push(Entry {
                    title: &writing.title,
                    route: &writing.route,
                    description: writing.description.as_deref(),
                    lang: writing.lang.as_ref(),
                }),
            }
        }
        let (undated, tiles) = (Entries(undated, Voice::of(self.lang)), Sheets::tiles(self.look));
        html! {
            @for (at, (year, group)) in years.iter().enumerate() {
                h2.structure::YEAR id=(Scope::Main.id(Part::Year(*year))) { (*year) }
                @if let Some(sizes) = &tiles {
                    ol.structure::TILES role="list" {
                        @for (n, writing) in group.iter().enumerate() { (self.tile(writing, sizes, self.first() && at == 0 && n == 0)) }
                    }
                } @else {
                    (Posts { writings: group, look: self.look, lang: self.lang })
                }
            }
            (undated)
            @if !index.is_empty() {
                @let (said, _) = voice.labelled(words);
                nav.structure::YEARS lang=[said] aria-label=(words.years) {
                    @for (year, page) in &index {
                        @let to = Scope::Main.id(Part::Year(*year)).on(page);
                        @if let Ok(to) = Url::checked(&to) { a href=(to) { (*year) } " " }
                    }
                }
            }
            @if newer.is_some() || older.is_some() {
                @let (said, within) = voice.labelled(words);
                nav.structure::NEAR lang=[said] aria-label=(words.nearby) {
                    @if let Some((n, route)) = newer { a href=(route) { small { (within.ink(words, words.newer)) } " " span { (within.ink(words, (words.page)(n))) } } }
                    @if let Some((n, route)) = older { a.structure::OLDER href=(route) { small { (within.ink(words, words.older)) } " " span { (within.ink(words, (words.page)(n))) } } }
                }
            }
        }
        .render_to(out)
    }
}

impl<'a> Page<'a> {
    /// The most letters of a text its opening words are: what is looked over beside a picture.
    const OPENING: usize = 200;

    /// So much of a text, up to a space where it has one.
    fn opening(mut text: String) -> String {
        if let Some((end, _)) = text.char_indices().nth(Self::OPENING) {
            text.truncate(end);
            text.truncate(text.rfind(char::is_whitespace).unwrap_or(end));
            text.push('\u{2026}');
        }
        text
    }

    /// A post as its picture, its title and what it says of itself. The first of all leads when it has a picture, and is
    /// told of by its opening words when its writer has none for it.
    fn tile(self, writing: &'a Writing, sizes: &Sizes<2>, first: bool) -> impl Render + use<'a> {
        let picture = self.site.preview(writing.image.as_ref(), Some(&writing.doc));
        let lead = Sheets::lead(self.look).filter(|_| first && picture.is_some());
        let sizes = lead.unwrap_or(*sizes);
        let tile = picture.map(|picture| Tile { site: self.site, picture, sizes });
        let voice = Voice::of(self.lang);
        let said = voice.writer(&writing.title, writing.lang.as_ref(), writing.title.as_str());
        let own = writing.description.clone().filter(|_| Sheets::summaries(self.look));
        let told = own.or_else(|| lead.and_then(|_| writing.doc.summary()).map(Self::opening));
        let day = When(writing.date(), Words::of(self.lang));
        // The link is a grid, so the words have a box of their own around what sets them apart.
        html! {
            li class=(lead.map(|_| structure::LEAD)) {
                a href=(&writing.route) { (tile) span { (said) } }
                @if let Some(told) = &told { p { (voice.writer(told, writing.lang.as_ref(), told.as_str())) } }
                (day)
            }
        }
    }
}

/// Posts under each other: the day, the title, and in looks with room for it what each says of itself.
pub struct Posts<'a> {
    pub writings: &'a [&'a Writing],
    pub look: Look,
    /// The language of the list.
    pub lang: Option<&'a Lang>,
}

impl Renderable for Posts<'_> {
    fn render_to(&self, out: &mut unspliced::Out<'_>) -> Result<(), unspliced::Halt> {
        let Self { writings, look, lang } = *self;
        let (words, summaries) = (Words::of(lang), Sheets::summaries(look));
        let voice = Voice::of(lang);
        html! {
            ol.structure::POSTS role="list" {
                @for writing in writings {
                    li {
                        (When(writing.date(), words)) " "
                        a href=(&writing.route) { (voice.writer(&writing.title, writing.lang.as_ref(), writing.title.as_str())) }
                        @if let Some(description) = writing.description.as_deref().filter(|_| summaries) {
                            p { (voice.writer(description, writing.lang.as_ref(), description)) }
                        }
                    }
                }
            }
        }
        .render_to(out)
    }
}
