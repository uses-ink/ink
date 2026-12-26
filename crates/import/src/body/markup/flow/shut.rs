use html5gum::{HtmlString, Token};

use super::Flow;
use crate::body::markup::part::Part;

/// What is left as it is or left out, until its end.
pub struct Shut {
    pub name: HtmlString,
    /// How many of that name are open in it.
    pub deep: usize,
    pub start: usize,
    pub kind: Kind,
}

/// What becomes of it.
pub enum Kind {
    /// It stays as written.
    Kept,
    /// A film that gave no address yet.
    Film,
    /// It is left out: something else says it.
    Out,
}

impl Flow<'_> {
    /// Goes on in something that is not read, up to its end.
    pub(super) fn shut(&mut self, token: &Token<usize>) {
        let Some(shut) = &mut self.shut else { return };
        match token {
            Token::StartTag(tag) if tag.name == shut.name && !tag.self_closing => shut.deep += 1,
            Token::StartTag(tag) if matches!(shut.kind, Kind::Film) => {
                if let Part::Source(Some(film)) = Part::of(&tag.name, &tag.attributes) {
                    shut.kind = Kind::Out;
                    self.line += film.link().text();
                }
            }
            Token::EndTag(tag) if tag.name == shut.name => {
                shut.deep -= 1;
                if shut.deep == 0
                    && let Some(Shut { start, kind, .. }) = self.shut.take()
                    && !matches!(kind, Kind::Out)
                {
                    self.keep(start, tag.span.end);
                }
            }
            _ => {}
        }
    }
}
