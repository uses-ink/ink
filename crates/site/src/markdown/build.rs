mod album;
mod bare;
mod brought;
mod end;
mod fill;
mod footnotes;
mod formula;
mod frame;
mod heading;
mod headings;
mod start;
mod typed;

use std::collections::BTreeSet;
use std::ops::Range;

use model::math::Notation;
use model::{Diagnostic, Guess, Level, Piece, Problem};
use pulldown_cmark::{Event, Tag};

use super::budget::Budget;
use super::code::{Code, Codes};
use super::lines::Source;
use super::markup::Lost;
use super::{Fence, Markdown, Read, Spot, Title, Written};
pub use bare::Bare;
use footnotes::Footnotes;
use frame::{Block, Frame, Inline};
use headings::Headings;
use typed::Typed;

/// Builds a document from pulldown-cmark's events, one open element per frame.
pub struct Builder<'a> {
    from: Written<'a>,
    source: Source<'a>,
    title: Title<'a>,
    /// The heading that is the title.
    found: Option<String>,
    frames: Vec<Frame>,
    blocks: Vec<Block>,
    footnotes: Footnotes,
    headings: Headings,
    /// The pictures without a description in the link that is open.
    silent: Vec<Spot>,
    /// The HTML there was.
    lost: Lost,
    /// The marks that tags began, in the order they did.
    typed: Vec<Typed>,
    /// What there is to say, in the order of the file.
    pub notes: Vec<Diagnostic>,
    depth: usize,
    /// How many open frames count against `depth`.
    open: usize,
    /// How many marks, links and pictures are open past `depth`, their text going to the frame around them.
    past: usize,
    flattened: bool,
    codes: Codes<'a>,
    /// What code may still be coloured.
    code: Budget,
    /// The languages ink has no colours for, which are noted once.
    plain: BTreeSet<String>,
    /// What math may still be drawn.
    math: Budget,
    notation: Notation,
    bare: &'a Bare,
    /// Whether the last text ended in a bracket the writer escaped, so what follows is no footnote.
    escaped: bool,
}

impl<'a> Builder<'a> {
    /// What a formula costs at least, in bytes: starting one takes as long as reading this much.
    const FORMULA: usize = 64;

    /// A builder that flattens quotes, lists and items nested too deep.
    pub fn new(
        from: Written<'a>,
        source: Source<'a>,
        limits: Markdown,
        title: Title<'a>,
        bare: &'a Bare,
        codes: Codes<'a>,
    ) -> Self {
        Self {
            from,
            source,
            title,
            found: None,
            frames: Vec::new(),
            blocks: Vec::new(),
            footnotes: Footnotes::default(),
            headings: Headings::default(),
            silent: Vec::new(),
            lost: Lost::default(),
            typed: Vec::new(),
            plain: BTreeSet::new(),
            notes: Vec::new(),
            depth: limits.depth,
            open: 0,
            past: 0,
            flattened: false,
            codes,
            code: Budget::new(limits.code),
            math: Budget::new(limits.math),
            notation: limits.notation,
            bare,
            escaped: false,
        }
    }

    /// Takes one event, found at a range of the text; `escaped` when a backslash is before it.
    pub fn event(&mut self, event: Event<'_>, range: Range<usize>, escaped: bool) {
        let spot = self.source.lines.spot(range.clone());
        let bracket = escaped && matches!(&event, Event::Text(text) if &**text == "[");
        match event {
            Event::Start(tag) => {
                if matches!(tag, Tag::BlockQuote(None)) {
                    self.called(range, spot);
                }
                self.start(tag, spot);
            }
            Event::End(end) => self.end(end),
            Event::Text(text) => {
                self.footnotes.look(&text, spot);
                self.text(&text);
            }
            Event::Code(code) => self.inline(Inline::Code(code.into_string())),
            Event::Html(html) => {
                if let Some(Frame::Html(block, _)) = self.frames.last_mut() {
                    block.push_str(&html);
                }
            }
            Event::InlineHtml(html) => self.tag(&html, spot),
            Event::FootnoteReference(label) => {
                let label = self.footnotes.label(&label);
                self.inline(Inline::Note(label));
            }
            Event::SoftBreak => {
                if !self.source.seamless(range) {
                    self.text(" ");
                }
            }
            Event::HardBreak => self.inline(Inline::Break),
            Event::Rule => self.block(Block::Rule),
            Event::TaskListMarker(done) => {
                // In a list with room between its items, the box is in the item's first paragraph.
                let item = self.frames.iter_mut().rfind(|frame| matches!(frame, Frame::Item(..) | Frame::Flat(_)));
                match item {
                    Some(Frame::Item(task, ..)) => *task = Some(done),
                    // An item that was flattened has no box; one around it is not this one's.
                    Some(_) => self.text(if done { "[x] " } else { "[ ] " }),
                    None => {}
                }
            }
            Event::InlineMath(typed) => self.math(typed.into_string(), false, range),
            Event::DisplayMath(typed) => self.math(typed.into_string(), true, range),
        }
        self.escaped = bracket;
    }

    /// The document, its title, and what was dropped or refused on the way.
    pub fn finish(mut self) -> Read {
        let (doc, found) = self.footnotes.number(self.blocks);
        self.notes.extend(self.lost.notes());
        self.notes.extend(found);
        self.codes.finish();
        Read { doc, title: self.found, notes: self.notes }
    }

    /// Whether a heading that starts or ends now is the first of the file, with nothing before it.
    fn opens(&self, level: Level) -> bool {
        level == Level::One && self.found.is_none() && self.blocks.is_empty() && self.frames.is_empty()
    }

    /// A block of code, with what its fence said of it.
    pub(super) fn listing(&mut self, fence: Fence, text: String, spot: Spot) {
        let lines = text.lines().count();
        let (highlight, all) = fence.highlight(lines);
        if let (false, Some(written)) = (all, &fence.marked) {
            self.notes.push(Diagnostic::on(spot.line, Problem::CodeLine(written.clone(), lines)));
        }
        let formula = fence.lang.as_deref() == Some("math");
        if formula && self.fenced(&text, spot) {
            return;
        }
        // One that could not be drawn is shown as typed, and was said.
        let code = self.code(fence.lang.as_deref().filter(|_| !formula), text, spot);
        self.block(Block::Code { lang: fence.lang, title: fence.title, highlight, code });
    }

    /// Code in its parts, or whole when ink does not know its language or has coloured enough in this file.
    pub(super) fn code(&mut self, lang: Option<&str>, text: String, spot: Spot) -> Vec<Piece> {
        let Some(lang) = lang else { return vec![Piece { token: None, text }] };
        if let Err(first) = self.code.spend(text.len().max(Code::LEAST)) {
            if first {
                self.notes.push(Diagnostic::on(spot.line, Problem::CodeBig));
            }
            return vec![Piece { token: None, text }];
        }
        self.codes.read(lang, &text).unwrap_or_else(|near| {
            if self.plain.insert(lang.to_owned()) {
                self.notes.push(Diagnostic::on(spot.line, Problem::CodeLang(Guess { written: lang.to_owned(), near })));
            }
            vec![Piece { token: None, text }]
        })
    }
}
