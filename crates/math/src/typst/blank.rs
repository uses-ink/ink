use super::Typst;
use crate::cursor::Cursor;
use crate::reader::{Found, Refusal};

impl<'a> Typst<'a> {
    /// Moves past spaces and comments; whether there were any.
    pub(super) fn skip(&mut self) -> bool {
        let from = self.scan.at.place();
        self.scan.at = self.ahead();
        self.scan.at.place() > from
    }

    /// The place after spaces and comments.
    #[inline]
    pub(super) fn ahead(&self) -> Cursor<'a> {
        Self::past(self.scan.at)
    }

    /// Refuses a comment here that never ends: all after it would be gone without a word.
    #[inline]
    pub(super) fn ended(at: Cursor<'a>) -> Found<()> {
        if at.rest().starts_with("/*") { Err(Refusal::open(at.place())) } else { Ok(()) }
    }

    #[inline]
    pub(super) fn past(mut ahead: Cursor<'a>) -> Cursor<'a> {
        ahead.blank(|rest| if rest.starts_with("//") || rest.starts_with("/*") { comment(rest) } else { 0 });
        ahead
    }
}

/// How long the comment is that starts here, to the end of its line or with those inside it; 0 for one that never ends.
#[cold]
fn comment(text: &str) -> usize {
    if text.starts_with("//") {
        return text.find('\n').unwrap_or(text.len());
    }
    let (mut rest, mut inside) = (text.as_bytes(), 0_usize);
    loop {
        match rest {
            [b'/', b'*', more @ ..] => (rest, inside) = (more, inside + 1),
            [b'*', b'/', more @ ..] => {
                (rest, inside) = (more, inside.saturating_sub(1));
                if inside == 0 {
                    return text.len() - rest.len();
                }
            }
            [_, more @ ..] => rest = more,
            [] => return 0,
        }
    }
}
