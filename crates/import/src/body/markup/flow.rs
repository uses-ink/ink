mod shut;
mod write;

use std::collections::BTreeMap;

use html5gum::{HtmlString, Token};

use super::around::Around;
use super::part::Part;
use super::prefix::Blocks;
use super::table::Table;
use super::{Given, tokens};
use crate::body::Body;
use shut::{Kind, Shut};

/// The words of a part, if it is some.
pub fn said(token: &Token<usize>) -> Option<String> {
    match token {
        Token::String(words) => Some(String::from_utf8_lossy(words).into_owned()),
        _ => None,
    }
}

/// Reads a block of HTML and writes it as markdown.
pub struct Flow<'a> {
    html: &'a str,
    blocks: Blocks,
    /// The words of the block that is open, their marks in them.
    line: String,
    /// The marks that are open.
    open: Vec<Open>,
    /// Where each tag ends last: one that opens after that is never closed.
    ends: BTreeMap<HtmlString, usize>,
    /// Words with all their blanks, and their language.
    pre: Option<(String, String)>,
    table: Option<Table>,
    /// What is left as it is or left out, until its end.
    shut: Option<Shut>,
}

/// A mark that is open.
#[derive(Clone)]
struct Open {
    name: HtmlString,
    around: Around,
    /// Where in the line it is.
    at: usize,
    /// Whether there were words in it, in this line or one before.
    said: bool,
}

impl<'a> Flow<'a> {
    /// A block of HTML, as markdown; as it was, when that would be out of all proportion.
    pub fn of(html: &'a str) -> String {
        let ends = tokens(html).filter_map(|token| match token {
            Token::EndTag(tag) => Some((tag.name, tag.span.start)),
            _ => None,
        });
        let mut flow = Self {
            html,
            blocks: Blocks::default(),
            line: String::new(),
            open: Vec::new(),
            ends: ends.collect(),
            pre: None,
            table: None,
            shut: None,
        };
        for token in tokens(html) {
            flow.take(token);
            if flow.size() > html.len().saturating_mul(Body::MOST) {
                return html.trim().to_owned();
            }
        }
        if let Some(Shut { start, .. }) = flow.shut.take() {
            flow.keep(start, html.len());
        }
        flow.pre();
        flow.close_all();
        flow.table(html.len());
        flow.blocks.text()
    }

    /// How long what is made of it is now, at least.
    fn size(&self) -> usize {
        self.blocks.len() + self.line.len() + self.table.as_ref().map_or(0, Table::places)
    }

    fn take(&mut self, token: Token<usize>) {
        if self.shut.is_some() {
            return self.shut(&token);
        }
        match token {
            Token::StartTag(tag) => {
                let part = Part::of(&tag.name, &tag.attributes);
                self.start(tag.name, part, &tag.attributes, tag.span.start, tag.span.end, tag.self_closing);
            }
            Token::EndTag(tag) => self.close(&tag.name, tag.span.start, tag.span.end),
            Token::Comment(said) => self.keep(said.span.start, said.span.end),
            token => {
                if let Some(words) = said(&token) {
                    self.words(&words);
                }
            }
        }
    }

    fn start(&mut self, name: HtmlString, part: Part, given: &Given, start: usize, end: usize, alone: bool) {
        let closed = !alone && self.ends.get(&name).is_some_and(|end| *end >= start);
        let mut shut = |kind| self.shut = Some(Shut { name: name.clone(), deep: 1, start, kind });
        match part {
            Part::Around(Around::Code) if self.pre.is_some() => {
                if let (Some((lang, _)), Some(said)) = (&mut self.pre, Part::lang(given)) {
                    *lang = said;
                }
            }
            Part::Around(around) => self.mark(name, around),
            Part::Picture(picture) => {
                self.line += &picture;
            }
            Part::Unseen(words) => self.line += &words,
            Part::Film(film) => {
                if closed {
                    shut(if film.is_some() { Kind::Out } else { Kind::Film });
                }
                match film {
                    Some(film) => {
                        self.line += film.link().text();
                    }
                    None if closed => {}
                    None => self.keep(start, end),
                }
            }
            Part::Break => self.breaks(),
            Part::Shut if alone => self.keep(start, end),
            Part::Shut => shut(Kind::Kept),
            Part::Odd => self.keep(start, end),
            Part::Plain | Part::Source(_) => {}
            Part::Rule => {
                self.end();
                self.add("---");
            }
            Part::Said(mark) => {
                self.end();
                self.mark(name, mark);
            }
            Part::List(from) => {
                self.end();
                self.blocks.list(from);
            }
            Part::Item => {
                self.end();
                self.blocks.item();
            }
            Part::Quote => {
                self.end();
                self.blocks.quote();
            }
            Part::Pre(lang) => {
                self.end();
                self.pre = Some((lang, String::new()));
            }
            Part::Table if self.table.is_none() => {
                self.end();
                self.table = Some(Table::new(start));
            }
            Part::Block | Part::Heading(_) | Part::Table => self.end(),
            Part::Row => {
                self.fill();
                self.table.iter_mut().for_each(Table::row);
            }
            Part::Cell(head, wide, tall) => {
                self.fill();
                self.end();
                if let Some(table) = &mut self.table {
                    table.tall |= tall;
                    table.cell(head, wide);
                }
            }
        }
    }
}
