use look::code;
use model::{Piece, Token};
use unspliced::{Class, Halt, Out, Renderable, html};

use crate::markdown::Code;

/// The parts of some code, each in the class of what it is.
#[derive(Clone, Copy)]
pub struct Pieces<'a>(pub &'a [Piece]);

impl Pieces<'_> {
    fn class(token: Token) -> Class {
        match token {
            Token::Comment => code::COMMENT,
            Token::String => code::STRING,
            Token::Constant => code::CONSTANT,
            Token::Keyword => code::KEYWORD,
            Token::Function => code::FUNCTION,
            Token::Type => code::TYPE,
            Token::Inserted => code::INSERTED,
            Token::Deleted => code::DELETED,
        }
    }
}

impl Renderable for Pieces<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        for Piece { token, text } in self.0 {
            match token {
                Some(token) => html! { span class=(Self::class(*token)) { (text) } }.render_to(out)?,
                None => html! { (text) }.render_to(out)?,
            }
        }
        Ok(())
    }
}

/// A command as someone types it at a prompt, coloured like one in a post. Its classes are in [`look::code`].
#[derive(Debug, Clone, Copy)]
pub struct Command<'a>(pub &'a str);

impl Renderable for Command<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        match Code::read("sh", self.0) {
            Ok(pieces) => Pieces(&pieces).render_to(out),
            Err(_) => html! { (self.0) }.render_to(out),
        }
    }
}
