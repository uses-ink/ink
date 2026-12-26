use model::{Anchor, Cite, Route};
use unspliced::{AsId, AsUrl, Url};

/// Which document of a page this is. A page shows its own text and the footer; the footer's ids are
/// scoped so a heading or a footnote never shares an id with one in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The page's own text: a writing, a readme.
    Main,
    /// The footer under every page.
    Footer,
}

/// A part of a document that has an id.
#[derive(Clone, Copy)]
pub enum Part<'a> {
    /// Where it begins.
    Text,
    /// A heading, whose id is its anchor.
    Heading(&'a Anchor),
    /// The footnote with this number.
    Note(usize),
    /// A reference to a footnote.
    Cite(Cite),
    /// The heading of a year in a list.
    Year(i16),
}

/// The id of an element on a page, and the link to it. Anchors hold no `:`, and all else does, so no two
/// parts share one.
pub struct Id(String);

impl Scope {
    /// The id of a part of this document.
    pub(super) fn id(self, part: Part<'_>) -> Id {
        let scope = match self {
            Self::Main => "",
            Self::Footer => "end:",
        };
        Id(match part {
            Part::Text => format!("{scope}text:"),
            Part::Heading(anchor) => format!("{scope}{anchor}"),
            Part::Note(number) => format!("{scope}note:{number}"),
            Part::Year(year) => format!("{scope}year:{year}"),
            Part::Cite(Cite { number, nth: 1 }) => format!("{scope}ref:{number}"),
            Part::Cite(Cite { number, nth }) => format!("{scope}ref:{number}:{nth}"),
        })
    }
}

impl Id {
    /// The link to it from another page than the one it is on.
    pub(super) fn on(&self, page: &Route) -> String {
        format!("{}#{}", page.href(), self.0)
    }

    /// The id itself.
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsId for Id {
    fn id(&self) -> unspliced::Id<'_> {
        // Anchors are never empty and hold no space, nor do numbers, so the check cannot refuse it.
        unspliced::Id::checked(&self.0).unwrap_or(unspliced::Id::new("section"))
    }
}

impl AsUrl for Id {
    fn url(&self) -> Url<'_> {
        Url::to(self.id())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use model::{Anchor, Cite};

    use super::{Part, Scope};

    #[test]
    fn no_two_parts_of_a_page_share_an_id() {
        let headings = ["note 1", "text:", "ref:1", "end:note:1", "!!"].map(Anchor::from_text);
        let cites = [(1, 1), (1, 2), (11, 1), (1, 11)].map(|(number, nth)| Part::Cite(Cite { number, nth }));
        let parts = headings.iter().map(Part::Heading).chain([Part::Text, Part::Note(1), Part::Note(11)]).chain(cites);
        let ids: Vec<_> = parts.flat_map(|part| [Scope::Main, Scope::Footer].map(|scope| scope.id(part).0)).collect();
        assert!(ids.iter().all(|id| unspliced::Id::checked(id).is_ok()));
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len(), "{ids:?}");
    }
}
