use model::{Called, Problem};
use pulldown_cmark::TagEnd;

use super::Builder;
use super::frame::{Block, Definition, Frame, Inline, Item};
use crate::markdown::Ref;

impl Builder<'_> {
    /// Closes an element: what its frame gathered goes to the frame around it, or to the document.
    pub fn end(&mut self, end: TagEnd) {
        match end {
            TagEnd::TableHead => {
                if let Some(Frame::Table(table)) = self.frames.last_mut() {
                    table.head = std::mem::take(&mut table.row);
                }
                return;
            }
            TagEnd::TableRow => {
                if let Some(Frame::Table(table)) = self.frames.last_mut() {
                    let row = std::mem::take(&mut table.row);
                    table.rows.push(row);
                }
                return;
            }
            TagEnd::MetadataBlock(_) => return,
            TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::Link
            | TagEnd::Image
                if self.past > 0 =>
            {
                self.past -= 1;
                return;
            }
            _ => {}
        }
        let Some(frame) = self.frames.pop() else { return };
        self.ended();
        self.open -= usize::from(frame.nests());
        match frame {
            Frame::Paragraph(inlines) => {
                let inlines = self.paragraph(inlines);
                self.block(Block::Paragraph(inlines));
            }
            Frame::Heading(level, text, spot) => self.heading(level, text, spot),
            Frame::Quote(callout, blocks) => self.block(Block::Quote { callout, blocks }),
            Frame::Code(fence, text, spot) => self.listing(fence, text, spot),
            Frame::Definitions(all) => self.block(Block::Definitions(all)),
            Frame::Term(inlines) => {
                let term = self.bare.link(inlines);
                match self.frames.last_mut() {
                    Some(Frame::Definitions(all)) => all.push(Definition { term, meanings: Vec::new() }),
                    // The list was flattened, so its terms are text like any other.
                    _ => self.block(Block::Paragraph(term)),
                }
            }
            Frame::Meaning(mut blocks, loose) => {
                if !loose.is_empty() {
                    blocks.push(Self::loose(self.bare, loose));
                }
                let term = match self.frames.last_mut() {
                    Some(Frame::Definitions(all)) => all.last_mut(),
                    _ => None,
                };
                match term {
                    Some(term) => term.meanings.push(blocks),
                    None => blocks.into_iter().for_each(|block| self.block(block)),
                }
            }
            Frame::List(start, items) => self.block(Block::List { start, items }),
            Frame::Item(task, mut blocks, loose) => {
                if !loose.is_empty() {
                    blocks.push(Self::loose(self.bare, loose));
                }
                if let Some(Frame::List(_, items)) = self.frames.last_mut() {
                    items.push(Item { task, blocks });
                }
            }
            Frame::Footnote(label, spot, blocks) => {
                self.footnotes.write(label, spot, blocks);
            }
            Frame::Flat(inlines) => {
                if !inlines.is_empty() {
                    let inlines = self.bare.link(inlines);
                    self.block(Block::Paragraph(inlines));
                }
            }
            Frame::Table(table) => self.block(Block::Table { align: table.align, head: table.head, rows: table.rows }),
            Frame::Cell(inlines) => {
                let inlines = self.bare.link(inlines);
                if let Some(Frame::Table(table)) = self.frames.last_mut() {
                    table.row.push(inlines);
                }
            }
            Frame::Span(mark, inner) => self.inline(Inline::Marked(mark, inner)),
            Frame::Link(target, title, text) => self.anchored(target, title, text),
            Frame::Picture(target, title, alt, spot) => {
                let linked = self.frames.iter().any(|frame| matches!(frame, Frame::Link(..)));
                // Each picture of a folder has its number to be called by.
                if alt.trim().is_empty() && (linked || !matches!(target, Ref::Album { .. })) {
                    self.silent.push(spot);
                    if !linked {
                        self.hushed(None);
                    }
                }
                self.inline(Inline::Picture { target, alt, title });
            }
            Frame::Html(block, spot) => self.lost.block(&block, spot),
        }
    }

    /// Closes a link. One with only pictures in it that say nothing is called as the title of the first that has one, or
    /// else as what it leads to, once that is known.
    fn anchored(&mut self, target: Ref, title: Option<String>, text: Vec<Inline>) {
        let silent =
            title.is_none() && target != Ref::Gone && !self.silent.is_empty() && Inline::plain(&text).trim().is_empty();
        let titled = || {
            Inline::deep(&text).find_map(|inline| match inline {
                Inline::Picture { title, .. } => title.clone().filter(|title| !title.trim().is_empty()),
                _ => None,
            })
        };
        let name = silent.then(titled).flatten();
        let target = if silent && name.is_none() {
            Ref::Silent(Box::new(target), std::mem::take(&mut self.silent))
        } else {
            self.hushed(name.as_ref());
            target
        };
        let name = name.map(|text| Called { text, lang: None });
        self.inline(Inline::Link { target, title, name, text });
    }

    /// Notes the pictures without a description that were met since the last time, and what the link around them is
    /// called when nothing else in it says.
    fn hushed(&mut self, link: Option<&String>) {
        self.notes.extend(self.silent.drain(..).map(|spot| spot.note(Problem::PictureAlt(link.cloned()))));
    }
}
