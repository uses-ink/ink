use look::structure;
use model::{Anchor, Block, Inline, Level, Writing};
use unspliced::{Halt, Out, Renderable, html};

use super::id::{Part, Scope};
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// The headings a long text opens with, to see what is in it and go there.
pub struct Contents<'a>(Vec<Entry<'a>>, &'static Words, Voice<'a>);

/// A heading, and those right under it.
struct Entry<'a> {
    anchor: &'a Anchor,
    text: String,
    under: Vec<Entry<'a>>,
}

impl<'a> Contents<'a> {
    /// The words from which a text is long: four minutes of reading.
    const WORDS: usize = 900;
    /// The fewest parts a long text has to have.
    const PARTS: usize = 3;

    /// Those of a writing; none when it is short and does not ask for them, or asks for none.
    #[must_use]
    pub fn of(writing: &'a Writing) -> Self {
        let long = || writing.doc.words() >= Self::WORDS;
        let all = Self::outline(&writing.doc.blocks);
        let shown = writing.contents.unwrap_or_else(|| all.len() >= Self::PARTS && long());
        let own = writing.lang.as_ref();
        Self(if shown { all } else { Vec::new() }, Words::of(own), Voice::of(own))
    }

    /// The headings of the two highest levels there are. One in a quote or a list is no part of the text.
    fn outline(blocks: &'a [Block<model::Link>]) -> Vec<Entry<'a>> {
        let heading = |block: &'a Block<model::Link>| match block {
            Block::Heading { level, anchor, text } => Some((*level, anchor, text)),
            _ => None,
        };
        let top = blocks.iter().filter_map(heading).map(|(level, ..)| level).min();
        let next = Level::under(top);
        let mut all: Vec<Entry<'a>> = Vec::new();
        for (level, anchor, text) in blocks.iter().filter_map(heading).filter(|(level, ..)| *level <= next) {
            let entry = Entry { anchor, text: Inline::plain(text), under: Vec::new() };
            match all.last_mut().filter(|_| Some(level) != top) {
                Some(above) => above.under.push(entry),
                None => all.push(entry),
            }
        }
        all
    }
}

impl Renderable for Contents<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        if self.0.is_empty() {
            return Ok(());
        }
        let name = self.1.contents;
        let (said, within) = self.2.labelled(self.1);
        html! {
            details class=((structure::CONTENTS, structure::OUTLINE)) {
                summary { (self.2.ink(self.1, name)) }
                nav lang=[said] aria-label=(name) {
                    a.structure::LEAP href=(Scope::Main.id(Part::Text)) { (within.ink(self.1, self.1.leap)) }
                    (Entries(&self.0, within))
                }
            }
        }
        .render_to(out)
    }
}

struct Entries<'a>(&'a [Entry<'a>], Voice<'a>);

impl Renderable for Entries<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        html! {
            ul {
                @for Entry { anchor, text, under } in self.0 {
                    li {
                        a href=(Scope::Main.id(Part::Heading(anchor))) { (self.1.writer(text, None, text.as_str())) }
                        @if !under.is_empty() { (Entries(under, self.1)) }
                    }
                }
            }
        }
        .render_to(out)
    }
}
