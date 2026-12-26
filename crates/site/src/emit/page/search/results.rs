use look::structure;
use model::{Href, Route};
use unspliced::{Halt, Out, Renderable, html};

use crate::emit::flow::Voice;
use crate::emit::page::when::When;
use crate::emit::words::Words;
use crate::search::{Hit, Passage};

/// Pages under each other: the title, then the day and where in the page the words are.
pub(super) struct Results<'a> {
    pub all: &'a [Hit<'a>],
    pub voice: Voice<'a>,
    pub words: &'static Words,
}

impl Results<'_> {
    /// The page, at the passage if it shows it.
    fn to(route: &Route, passage: Option<&Passage>) -> Href {
        let shown = passage.filter(|passage| passage.shown);
        shown.map_or_else(|| Href::to(route, None), |passage| Href::passage(route, &passage.text()))
    }
}

impl Renderable for Results<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { all, voice, words } = *self;
        html! {
            ul.structure::ENTRIES role="list" {
                @for Hit { page, titled, passage } in all {
                    li {
                        a href=(Self::to(page, passage.as_ref())) { (voice.writer(&titled.title, titled.lang.as_ref(), titled.title.as_str())) }
                        @if titled.date.is_some() || passage.is_some() { p {
                            (When::full(titled.date, words))
                            @if let Some(passage) = passage { " " (voice.writer(&passage.text(), titled.lang.as_ref(), Quote(passage))) }
                        } }
                    }
                }
            }
        }
        .render_to(out)
    }
}

/// A passage with the words that were found set apart.
struct Quote<'a>(&'a Passage);

impl Renderable for Quote<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Passage { parts, cut: (before, after), .. } = self.0;
        html! {
            @if *before { "\u{2026}\u{a0}" }
            @for (found, text) in parts { @if *found { strong { (text.as_str()) } } @else { (text.as_str()) } }
            @if *after { "\u{a0}\u{2026}" }
        }
        .render_to(out)
    }
}
