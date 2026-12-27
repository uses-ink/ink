use super::Formula;
use crate::{Anchor, Lang, Route};

/// A run of text inside a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline<T, N = Cite> {
    /// Plain text.
    Text(String),
    /// Code inside a sentence.
    Code(String),
    /// A formula.
    Math(Formula),
    /// Text marked in some way.
    Marked(Mark, Vec<Inline<T, N>>),
    /// A link around some text.
    Link {
        /// Where it goes.
        target: T,
        /// The tooltip.
        title: Option<String>,
        /// What it is called, when nothing in it says.
        name: Option<Called>,
        /// The linked text.
        text: Vec<Inline<T, N>>,
    },
    /// A picture with its description.
    Picture {
        /// The picture.
        target: T,
        /// What it shows, for people who cannot see it.
        alt: String,
        /// The tooltip.
        title: Option<String>,
    },
    /// A forced line break.
    Break,
    /// A reference to a footnote.
    Note(N),
}

/// What a link that says nothing itself is called to who hears it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Called {
    /// The words.
    pub text: String,
    /// The language they are in, where that is known.
    pub lang: Option<Lang>,
}

/// How text is marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Emphasis.
    Emphasis,
    /// Strong emphasis.
    Strong,
    /// Struck through.
    Strike,
    /// Raised.
    Superscript,
    /// Lowered.
    Subscript,
}

/// A reference to a footnote, by number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cite {
    /// The footnote's number, from 1 in reading order.
    pub number: usize,
    /// Which reference to it this is, from 1, so each has an id of its own.
    pub nth: usize,
}

/// Where a link goes once the site is assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// A page or file of this site, maybe at an anchor.
    Route(Route, Option<Anchor>),
    /// Somewhere else on the web, checked to be a safe scheme.
    Web(unspliced::UrlBuf),
    /// An anchor on the same page.
    Anchor(Anchor),
    /// The pictures of a folder, each shown where this one is.
    Album(Vec<Route>),
    /// Nowhere: the target was missing or refused, so the text shows without a link.
    Gone,
}

impl Link {
    /// What of this site a picture that points here shows.
    #[must_use]
    pub fn pictures(&self) -> &[Route] {
        match self {
            Self::Route(route, _) => std::slice::from_ref(route),
            Self::Album(routes) => routes,
            Self::Web(_) | Self::Anchor(_) | Self::Gone => &[],
        }
    }
}
