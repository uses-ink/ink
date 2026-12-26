use model::{Address, Anchor, Diagnostic, Local, Path, Problem, Reference};
use unspliced::UrlBuf;

use super::Spot;

/// Where a link points, before the site is assembled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ref {
    /// Something of this site.
    Local {
        /// What it leads to.
        to: Local,
        /// Whether it is to be shown there and not linked to.
        shown: bool,
        /// It as written, for a note.
        written: String,
        /// Where it is written.
        spot: Spot,
    },
    /// Somewhere on the web.
    Web(UrlBuf),
    /// An anchor of the same document, and where it is written.
    Here(Anchor, Spot),
    /// Nowhere: empty, or refused.
    Gone,
    /// Any of these, around nothing but pictures without a description, and where those are.
    Silent(Box<Ref>, Vec<Spot>),
}

/// The file a document is read from, which its links are relative to.
#[derive(Debug, Clone, Copy)]
pub struct Written<'a> {
    /// The site.
    pub address: &'a Address,
    /// The file.
    pub path: &'a Path,
}

impl Written<'_> {
    /// The same for a picture, which must come from where a browser takes one.
    pub fn picture(self, written: &str, spot: Spot) -> (Ref, Option<Diagnostic>) {
        if written.trim().is_empty() {
            return self.read(written, spot);
        }
        match self.address.read(self.path, written) {
            Ok(Reference::Plain) => (Ref::Gone, Some(spot.note(Problem::PictureHttp { link: written.to_owned() }))),
            Ok(Reference::Here(_)) => (Ref::Gone, Some(spot.note(Problem::PicturePage { link: written.to_owned() }))),
            Ok(Reference::Local(to)) => (Ref::Local { to, shown: true, written: written.to_owned(), spot }, None),
            _ => self.read(written, spot),
        }
    }

    /// Where a destination `written` at `spot` leads; a refused one is `Gone`, with a note.
    pub fn read(self, written: &str, spot: Spot) -> (Ref, Option<Diagnostic>) {
        if written.trim().is_empty() {
            return (Ref::Gone, Some(spot.note(Problem::LinkEmpty)));
        }
        let refused = || (Ref::Gone, Some(spot.note(Problem::LinkRefused { link: written.to_owned() })));
        match self.address.read(self.path, written) {
            Ok(Reference::Local(to)) => (Ref::Local { to, shown: false, written: written.to_owned(), spot }, None),
            Ok(Reference::Here(anchor)) => (Ref::Here(anchor, spot), None),
            Ok(Reference::Web | Reference::Plain) => {
                UrlBuf::checked(written.to_owned()).map_or_else(|_| refused(), |url| (Ref::Web(url), None))
            }
            Err(_) => refused(),
        }
    }
}
