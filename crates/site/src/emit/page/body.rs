mod abroad;
mod block;
mod cell;
mod code;
mod figure;
mod inline;
mod listing;
mod math;
mod room;
mod shot;

use std::collections::BTreeMap;

use look::{Sheets, structure};
use model::{Block, Cite, Hash, Lang, Look, Mailed, Medium, Picture, Prose, Route, Site, Tint};
use unspliced::image::Sizes;
use unspliced::{Halt, Out, Raw, Render, Renderable, html};

use super::id::{Part, Scope};
use crate::emit::flow::{Flow, Voice};
use crate::emit::words::{Tongue, Words};
use crate::emit::xml::Quoted;
use abroad::Abroad;
use block::Blocks;
pub use code::Command;
use code::Pieces;
use inline::Inlines;
pub use shot::Tile;

/// What a document needs from its page to be drawn: the site's pictures, the width it is read at, the
/// scope its ids live in, and the words of its language.
struct Shown<'a> {
    pictures: &'a BTreeMap<Route, Picture>,
    sizes: Sizes<2>,
    scope: Scope,
    /// Set when it is read away from its page.
    abroad: Option<Abroad<'a>>,
    words: &'static Words,
    /// What it stands in.
    voice: Voice<'a>,
    /// The block its document opens with, on a page.
    opening: Option<&'a Block<model::Link>>,
}

/// A document as HTML: its blocks, then its footnotes.
#[derive(Clone, Copy)]
pub struct Body<'a> {
    doc: &'a Prose,
    site: &'a Site,
    look: Look,
    scope: Scope,
    words: &'static Words,
    /// What it stands in.
    voice: Voice<'a>,
}

impl<'a> Body<'a> {
    /// A document of `site`, drawn for a page in `look`, its ids in `scope`.
    #[must_use]
    pub fn new(doc: &'a Prose, site: &'a Site, look: Look, scope: Scope) -> Self {
        let lang = site.settings.lang.as_ref();
        Self { doc, site, look, scope, words: Words::of(lang), voice: Voice::of(lang) }
    }

    /// The same, for a document in `lang`: ink's own words in it are those of that language.
    #[must_use]
    pub fn speaking(self, lang: Option<&'a Lang>) -> Self {
        Self { words: Words::of(lang), voice: Voice::of(lang), ..self }
    }

    /// The document on the page at `page`, as text that holds HTML, the way a feed has it.
    pub(in crate::emit) fn quoted(&self, page: &'a Route) -> Quoted {
        let abroad = Abroad { address: &self.site.settings.address, page, narrowest: self.site.narrowest };
        // A reader of a feed knows nothing of the page, and starts from the left.
        let quote = || {
            let body = Self { voice: Voice { flow: Flow::Ltr, ..self.voice }, ..*self };
            Quoted::of(&Fresh(body, Some(abroad)).html())
        };
        let from = || Hash::digest(&(self.from(), abroad));
        self.doc.drawn(Medium::Feed, from, quote).unwrap_or_else(|| quote().into()).into()
    }

    /// The hash of all that decides how the document is drawn, besides itself.
    fn from(&self) -> Hash {
        let pictures = self.doc.pictures().iter().filter_map(|route| self.site.pictures.get(route));
        let faces: Vec<_> = pictures.map(|picture| self.face(picture)).collect();
        let words: (Tongue, bool) = self.words.key();
        Hash::digest(&(self.scope, self.look, words, self.voice.flow, faces))
    }
}

/// What a page says of a picture.
#[derive(Hash)]
struct Face<'a> {
    route: &'a Route,
    size: Option<(u32, u32)>,
    tint: Option<Tint>,
    copies: Vec<(&'a Route, u32)>,
    mailed: Option<&'a Route>,
    /// Whether a feed shows its words alone.
    worded: bool,
    dark: Option<Box<Face<'a>>>,
}

impl<'a> Body<'a> {
    fn face(&self, picture: &'a Picture) -> Face<'a> {
        let Picture { route, size, tint, variants, mailed, dark, .. } = picture;
        let dark = dark.as_ref().and_then(|route| self.site.pictures.get(route));
        Face {
            route,
            size: *size,
            tint: *tint,
            copies: variants.iter().map(|copy| (&copy.route, copy.width)).collect(),
            mailed: mailed.copy().map(|jpeg| &jpeg.route),
            worded: matches!(mailed, Mailed::Words),
            dark: dark.map(|dark| Box::new(self.face(dark))),
        }
    }
}

impl Renderable for Body<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        match self.doc.drawn(Medium::Page, || self.from(), || Fresh(*self, None).html()) {
            Some(drawn) => Raw::trusted(&drawn).render_to(out),
            None => Fresh(*self, None).render_to(out),
        }
    }
}

/// A document drawn now, for one place.
struct Fresh<'a>(Body<'a>, Option<Abroad<'a>>);

impl Renderable for Fresh<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self(Body { doc, site, look, scope, words, voice }, abroad) = *self;
        let flow = voice.flow;
        let opening = doc.blocks.first().filter(|_| abroad.is_none());
        let shown =
            &Shown { pictures: &site.pictures, sizes: Sheets::sizes(look), scope, abroad, words, voice, opening };
        Blocks(&doc.blocks, shown, flow).render_to(out)?;
        if doc.notes.is_empty() {
            return Ok(());
        }
        let notes = &doc.notes;
        html! {
            section.structure::NOTES {
                ol {
                    @for (n, note) in notes.iter().enumerate() {
                        li id=(shown.scope.id(Part::Note(n + 1))) dir=[flow.turn(note.blocks.iter().flat_map(Flow::words))] {
                            (Note { blocks: Blocks(&note.blocks, shown, Flow::read(note.blocks.iter().flat_map(Flow::words)).unwrap_or(flow)), n: n + 1 })
                        }
                    }
                }
            }
        }
        .render_to(out)
    }
}

/// A footnote's text with its way back at the end of its last paragraph.
struct Note<'a> {
    blocks: Blocks<'a>,
    n: usize,
}

impl Renderable for Note<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Blocks(blocks, shown, flow) = self.blocks;
        let back = shown.down(Part::Cite(Cite { number: self.n, nth: 1 }));
        let Words { back: word, cited, .. } = shown.words;
        let way = cited(self.n);
        match blocks.split_last() {
            Some((Block::Paragraph(last), before)) => html! {
                (Blocks(before, shown, flow)) p { (Inlines(last, shown, false)) " " a href=(&back) aria-label=(way) { (shown.voice.ink(shown.words, *word)) } }
            }
            .render_to(out),
            _ => html! { (self.blocks) " " a href=(&back) aria-label=(way) { (shown.voice.ink(shown.words, *word)) } }.render_to(out),
        }
    }
}
