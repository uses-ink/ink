use look::structure;
use model::{Lang, SectionId, Series, Site, Writing, WritingId};
use unspliced::keyword::AriaCurrent;
use unspliced::{Halt, Out, Renderable, html};

use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// What leads on from a writing: to the parts of its series, or else to the posts just before and after it in
/// its folder.
#[derive(Clone, Copy, Default)]
pub struct Near<'a> {
    /// The one on the left, and what it is.
    left: Option<Way<'a>>,
    /// The one on the right.
    right: Option<Way<'a>>,
    /// Where it is in its series.
    pub part: Option<Part<'a>>,
    /// The writing they lead on from.
    from: Option<&'a Writing>,
}

/// What a writing is to the one shown.
#[derive(Clone, Copy)]
enum Step {
    Newer,
    Older,
    Previous,
    Next,
}

impl Step {
    fn said(self, words: &'static Words) -> &'static str {
        match self {
            Self::Newer => words.newer,
            Self::Older => words.older,
            Self::Previous => words.previous_part,
            Self::Next => words.next_part,
        }
    }
}

/// A writing, and what it is to the one shown.
type Way<'a> = (Step, &'a Writing);

/// One part of a series.
#[derive(Clone, Copy)]
pub struct Part<'a> {
    site: &'a Site,
    series: &'a Series,
    /// The language of the writing they stand on.
    lang: Option<&'a Lang>,
    /// How many come before it.
    at: usize,
}

impl<'a> Near<'a> {
    /// The neighbours of every writing of the site, in the site's order.
    pub fn all(site: &'a Site) -> Vec<Self> {
        let mut all: Vec<Self> =
            site.writings.iter().map(|writing| Self { from: Some(writing), ..Self::default() }).collect();
        let folders = std::iter::once((None, &site.home.posts));
        let folders = folders.chain(site.sections.iter().enumerate().map(|(n, s)| (Some(SectionId(n)), &s.writings)));
        for (folder, list) in folders {
            let own =
                |id: &WritingId| site.writings.get(id.0).is_some_and(|w| w.section == folder && w.date().is_some());
            let posts: Vec<WritingId> = list.ids().filter(own).collect();
            Self::along(site, &posts, [Step::Newer, Step::Older], &mut all);
        }
        for series in &site.series {
            Self::along(site, &series.parts, [Step::Previous, Step::Next], &mut all);
            for (at, id) in series.parts.iter().enumerate() {
                if let Some(near) = all.get_mut(id.0) {
                    let lang = near.from.and_then(|writing| writing.lang.as_ref());
                    near.part = Some(Part { site, series, lang, at });
                }
            }
        }
        all
    }

    /// The words of the writing they lead on from.
    fn words(&self) -> &'static Words {
        Words::of(self.from.and_then(|writing| writing.lang.as_ref()))
    }

    /// Gives each of these the one before it on the left, and the one after it on the right.
    fn along(site: &'a Site, ids: &[WritingId], [left, right]: [Step; 2], all: &mut [Self]) {
        for (at, id) in ids.iter().enumerate() {
            let to = |n: Option<usize>, what| Some((what, site.writings.get(ids.get(n?)?.0)?));
            if let Some(near) = all.get_mut(id.0) {
                (near.left, near.right) = (to(at.checked_sub(1), left), to(at.checked_add(1), right));
                near.part = None;
            }
        }
    }
}

impl<'a> Renderable for Near<'a> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { left, right, from, .. } = self;
        if left.is_none() && right.is_none() {
            return Ok(());
        }
        let words = self.words();
        let own = from.and_then(|writing| writing.lang.as_ref());
        let (said, voice) = Voice::of(own).labelled(words);
        let link = |(what, to): (Step, &'a Writing)| {
            let what = voice.ink(words, what.said(words));
            (what, &to.route, voice.writer(&to.title, to.lang.as_ref(), to.title.as_str()))
        };
        let (left, right) = (left.map(link), right.map(link));
        html! {
            nav.structure::NEAR lang=[said] aria-label=(words.nearby) {
                @if let Some((what, route, title)) = &left { a href=(route) { small { (what) } " " span { (title) } } }
                @if let Some((what, route, title)) = &right { a.structure::OLDER href=(route) { small { (what) } " " span { (title) } } }
            }
        }
        .render_to(out)
    }
}

impl Renderable for Part<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { site, series, lang, at } = self;
        let (words, voice) = (Words::of(*lang), Voice::of(*lang));
        let parts: Vec<&Writing> = series.parts.iter().filter_map(|id| site.writings.get(id.0)).collect();
        let name = series.name.as_str();
        html! {
            details.structure::CONTENTS {
                summary { (voice.ink(words, (words.part)(*at + 1, parts.len(), name))) }
                nav aria-label=(name) {
                    ol {
                        @for (n, part) in parts.iter().enumerate() {
                            (Listed { voice, part, here: n == *at })
                        }
                    }
                }
            }
        }
        .render_to(out)
    }
}

/// A part of a series in its list: the one being read is no link.
struct Listed<'a> {
    voice: Voice<'a>,
    part: &'a Writing,
    here: bool,
}

impl Renderable for Listed<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { voice, part, here } = *self;
        let title = voice.writer(&part.title, part.lang.as_ref(), part.title.as_str());
        html! { li { @if here { b aria-current=(AriaCurrent::Page) { (title) } } @else { a href=(&part.route) { (title) } } } }.render_to(out)
    }
}
