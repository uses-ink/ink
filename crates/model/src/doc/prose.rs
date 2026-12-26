use std::ops::Deref;
use std::sync::{Arc, OnceLock};

use super::{Block, Doc, Inline, Link};
use crate::{Hash, Recall, Route, Wording};

/// A document as a site shows it, with what its pages ask of it more than once.
#[derive(Debug)]
pub struct Prose {
    doc: Doc<Link>,
    words: usize,
    pictures: Vec<Route>,
    wording: OnceLock<Arc<Wording>>,
    drawn: Option<Drawn>,
}

/// How a document was last drawn, for each place it shows.
#[derive(Debug, Default)]
struct Drawn {
    page: Recall<Hash, Arc<str>>,
    feed: Recall<Hash, Arc<str>>,
}

/// Where a document is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medium {
    /// On a page.
    Page,
    /// In a feed, as text that holds a page.
    Feed,
}

impl Prose {
    /// The same document, which holds on to how it was drawn: one that the next build may show again.
    #[must_use]
    pub fn lasting(self) -> Self {
        Self { drawn: Some(Drawn::default()), ..self }
    }

    /// How many words it holds, code included, for a reading time.
    #[must_use]
    pub fn words(&self) -> usize {
        self.words
    }

    /// What it says, for who looks for words in it. It is worked out once.
    #[must_use]
    pub fn wording(&self) -> Arc<Wording> {
        Arc::clone(self.wording.get_or_init(|| Arc::new((&self.doc).into())))
    }

    /// The pictures of this site in it, footnotes included, in reading order.
    #[must_use]
    pub fn pictures(&self) -> &[Route] {
        &self.pictures
    }

    /// What the text says a picture shows, where it first says it.
    #[must_use]
    pub fn alt(&self, route: &Route) -> Option<&str> {
        let notes = self.doc.notes.iter().map(|note| note.blocks.as_slice());
        let blocks = std::iter::once(self.doc.blocks.as_slice()).chain(notes).flat_map(Block::deep);
        blocks.flat_map(Block::lines).flat_map(Inline::deep).find_map(|inline| match inline {
            Inline::Picture { target: Link::Route(shown, _), alt, .. } => {
                (shown == route && !alt.is_empty()).then_some(alt.as_str())
            }
            _ => None,
        })
    }

    /// It as `draw` draws it for `medium`, `from` being the hash of all that decides how besides the document; `None`
    /// when it holds on to nothing.
    pub fn drawn(
        &self,
        medium: Medium,
        from: impl FnOnce() -> Hash,
        draw: impl FnOnce() -> String,
    ) -> Option<Arc<str>> {
        let drawn = self.drawn.as_ref()?;
        let last = match medium {
            Medium::Page => &drawn.page,
            Medium::Feed => &drawn.feed,
        };
        Some(last.of(from(), |_| draw().into()))
    }
}

impl From<Doc<Link>> for Prose {
    fn from(doc: Doc<Link>) -> Self {
        let inlines = doc.all().flat_map(Block::lines).flat_map(Inline::deep);
        let pictures = inlines.filter_map(|inline| match inline {
            Inline::Picture { target: Link::Route(route, _), .. } => Some(route.clone()),
            _ => None,
        });
        Self { words: doc.words(), pictures: pictures.collect(), doc, wording: OnceLock::new(), drawn: None }
    }
}

impl Deref for Prose {
    type Target = Doc<Link>;

    fn deref(&self) -> &Doc<Link> {
        &self.doc
    }
}

#[cfg(test)]
mod tests {
    use super::{Medium, Prose};
    use crate::{Doc, Hash};

    #[test]
    fn what_lasts_is_drawn_once_for_each_place_it_shows() {
        let prose = Prose::from(Doc { blocks: Vec::new(), notes: Vec::new() });
        let drawn = |prose: &Prose, medium, text: &str| prose.drawn(medium, || Hash::of(b"how"), || text.to_owned());
        assert_eq!(drawn(&prose, Medium::Page, "a"), None);
        let prose = prose.lasting();
        assert_eq!(drawn(&prose, Medium::Page, "a").as_deref(), Some("a"));
        assert_eq!(drawn(&prose, Medium::Page, "b").as_deref(), Some("a"));
        assert_eq!(drawn(&prose, Medium::Feed, "b").as_deref(), Some("b"));
    }
}
