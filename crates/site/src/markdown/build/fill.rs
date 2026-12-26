use super::Builder;
use super::frame::{Block, Frame, Inline};

impl Builder<'_> {
    pub(super) fn text(&mut self, text: &str) {
        match self.frames.last_mut() {
            Some(Frame::Code(_, code, _)) => code.push_str(text),
            _ => self.inline(Inline::Text(text.to_owned())),
        }
    }

    pub(super) fn inline(&mut self, inline: Inline) {
        let target = match self.frames.last_mut() {
            Some(
                Frame::Paragraph(inlines)
                | Frame::Heading(_, inlines, _)
                | Frame::Cell(inlines)
                | Frame::Span(_, inlines)
                | Frame::Link(.., inlines)
                | Frame::Item(_, _, inlines)
                | Frame::Term(inlines)
                | Frame::Meaning(_, inlines)
                | Frame::Flat(inlines),
            ) => inlines,
            Some(Frame::Picture(.., alt, _)) => {
                alt.push_str(&Inline::plain(std::slice::from_ref(&inline)));
                return;
            }
            Some(Frame::Html | Frame::Code(..)) => return,
            _ => {
                self.block(Block::Paragraph(vec![inline]));
                return;
            }
        };
        match (target.last_mut(), inline) {
            (Some(Inline::Text(before)), Inline::Text(more)) if !self.escaped => before.push_str(&more),
            (_, inline) => target.push(inline),
        }
    }

    pub(super) fn block(&mut self, block: Block) {
        // What was flattened around it was said before it.
        let holds = |frame: &Frame| {
            matches!(frame, Frame::Quote(..) | Frame::Footnote(..) | Frame::Item(..) | Frame::Meaning(..))
        };
        let inside = self.frames.iter().rposition(holds).unwrap_or_default();
        let flat = self.frames.iter_mut().skip(inside).filter_map(|frame| match frame {
            Frame::Flat(inlines) if !inlines.is_empty() => {
                Some(Block::Paragraph(self.bare.link(std::mem::take(inlines))))
            }
            _ => None,
        });
        for text in flat.collect::<Vec<_>>() {
            self.place(text);
        }
        self.place(block);
    }

    fn place(&mut self, block: Block) {
        for frame in self.frames.iter_mut().rev() {
            match frame {
                Frame::Quote(_, blocks) | Frame::Footnote(_, _, blocks) => {
                    blocks.push(block);
                    return;
                }
                Frame::Item(_, blocks, loose) | Frame::Meaning(blocks, loose) => {
                    if !loose.is_empty() {
                        blocks.push(Block::Plain(self.bare.link(std::mem::take(loose))));
                    }
                    blocks.push(block);
                    return;
                }
                _ => {}
            }
        }
        self.blocks.push(block);
    }
}
