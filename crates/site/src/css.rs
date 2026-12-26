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

    /// What the `url()` of `text` name, and the strings of its `image-set()`, in blocks of any kind.
    pub fn urls(text: &str) -> Vec<String> {
        let mut urls = Vec::new();
        Self::named(&mut Parser::new(text), &mut urls, false, 0);
        urls
    }

    fn named(parser: &mut Parser<'_>, urls: &mut Vec<String>, strings: bool, depth: usize) {
        while let Ok(token) = parser.next().cloned() {
            match token {
                Token::UnquotedUrl(url) => urls.push(url.to_string()),
                // In an `image-set`, a string alone names a picture as well.
                Token::QuotedString(url) if strings => urls.push(url.to_string()),
                Token::Function(name) if name.eq_ignore_ascii_case("url") => {
                    let quoted = parser.parse_nested_block(|inner| {
                        inner.expect_string().map(ToString::to_string).map_err(ParseError::<()>::from)
                    });
                    urls.extend(quoted.ok());
                }
                opened @ (Token::Function(_)
                | Token::ParenthesisBlock
                | Token::SquareBracketBlock
                | Token::CurlyBracketBlock)
                    if depth < Self::DEEP =>
                {
                    // Also with a vendor's prefix before it.
                    let set =
                        matches!(&opened, Token::Function(name) if name.to_ascii_lowercase().ends_with("image-set"));
                    // What is left of a block that is not read to its end is skipped.
                    let inside = parser.parse_nested_block(|inner| {
                        Self::named(inner, urls, set, depth + 1);
                        Ok::<_, ParseError<()>>(())
                    });
                    debug_assert!(inside.is_ok());
                }
                _ => {}
            }
        }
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
