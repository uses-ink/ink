#[cfg(test)]
mod tests;

use cssparser::{ParseError, Parser, Token};
use model::{Barred, Diagnostic, Problem};

use crate::markdown::Lines;

/// Reads a writer's CSS for what a browser would drop without a word: it goes on the site as it is.
pub struct Css<'a> {
    lines: &'a Lines,
    notes: Vec<Diagnostic>,
}

impl Css<'_> {
    /// How deep blocks are looked into; what is deeper is taken as it is.
    const DEEP: usize = 32;

    /// What there is to say of `text`.
    pub fn notes(text: &str) -> Vec<Diagnostic> {
        let mut css = Css { lines: &Lines::new(text, 1), notes: Vec::new() };
        css.block(&mut Parser::new(text), false, 0);
        css.notes
    }

    /// Reads to the end of a block, and says where that is.
    fn block(&mut self, parser: &mut Parser<'_>, font: bool, depth: usize) -> usize {
        // Whether the block that comes next is a font.
        let mut face = false;
        loop {
            parser.skip_whitespace();
            let start = parser.position().byte_index();
            let Ok(token) = parser.next().cloned() else { return start };
            let place = start..parser.position().byte_index();
            let problem = match token {
                Token::AtKeyword(name) if name.eq_ignore_ascii_case("import") => Problem::StyleBarred(Barred::Import),
                Token::AtKeyword(name) => {
                    face = name.eq_ignore_ascii_case("font-face");
                    continue;
                }
                Token::UnquotedUrl(_) if font => Problem::StyleBarred(Barred::Font),
                Token::Function(name) if font && name.eq_ignore_ascii_case("url") => Problem::StyleBarred(Barred::Font),
                Token::Semicolon => {
                    face = false;
                    continue;
                }
                Token::CloseCurlyBracket => Problem::StyleBrace,
                Token::CurlyBracketBlock if depth < Self::DEEP => {
                    let font = std::mem::take(&mut face);
                    let inside =
                        parser.parse_nested_block(|inner| Ok::<_, ParseError<()>>(self.block(inner, font, depth + 1)));
                    // The brace that closes it comes after all that is in it.
                    if inside.is_ok_and(|end| end < parser.position().byte_index()) {
                        continue;
                    }
                    Problem::StyleBrace
                }
                _ => continue,
            };
            self.notes.push(self.lines.spot(place).note(problem));
        }
    }
}
