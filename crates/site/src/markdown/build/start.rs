use model::{Diagnostic, Mark, Problem};
use pulldown_cmark::{CodeBlockKind, LinkType, Tag};

use super::Builder;
use super::frame::{Frame, Table};
use crate::markdown::{Fence, Ref, Spot};

impl Builder<'_> {
    pub(super) fn start(&mut self, tag: Tag<'_>, spot: Spot) {
        let frame = match tag {
            Tag::Paragraph => Frame::Paragraph(Vec::new()),
            Tag::Heading { level, .. } => {
                let level = Frame::level(level);
                // A footnote is read at the end of the page, not between the headings around it.
                let apart = self.frames.iter().any(|frame| matches!(frame, Frame::Footnote(..)));
                // The one that opens a file is its title, with nothing between it and the first of the body.
                let title = self.opens(level);
                if !title
                    && !apart
                    && let Err(next) = self.headings.follow(level)
                {
                    self.notes.push(Diagnostic::on(spot.line, Problem::HeadingSkip { next }));
                }
                Frame::Heading(level, Vec::new(), spot)
            }
            Tag::BlockQuote(_)
            | Tag::List(_)
            | Tag::Item
            | Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition
                if self.open >= self.depth =>
            {
                self.deep(spot);
                Frame::Flat(Vec::new())
            }
            Tag::Emphasis
            | Tag::Strong
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
            | Tag::Link { .. }
            | Tag::Image { .. }
                if self.open >= self.depth =>
            {
                self.deep(spot);
                self.past += 1;
                return;
            }
            Tag::BlockQuote(kind) => Frame::Quote(kind.map(Frame::callout), Vec::new()),
            Tag::CodeBlock(kind) => {
                let fence = match kind {
                    CodeBlockKind::Fenced(fence) => Fence::read(&fence),
                    CodeBlockKind::Indented => Fence::default(),
                };
                Frame::Code(fence, String::new(), spot)
            }
            Tag::List(start) => Frame::List(start, Vec::new()),
            Tag::Item => Frame::Item(None, Vec::new(), Vec::new()),
            Tag::FootnoteDefinition(label) => Frame::Footnote(label.into_string(), spot, Vec::new()),
            Tag::Table(align) => {
                Frame::Table(Table { align: align.into_iter().map(Frame::align).collect(), ..Table::default() })
            }
            Tag::TableCell => Frame::Cell(Vec::new()),
            Tag::Emphasis => Frame::Span(Mark::Emphasis, Vec::new()),
            Tag::Strong => Frame::Span(Mark::Strong, Vec::new()),
            Tag::Strikethrough => Frame::Span(Mark::Strike, Vec::new()),
            Tag::Superscript => Frame::Span(Mark::Superscript, Vec::new()),
            Tag::Subscript => Frame::Span(Mark::Subscript, Vec::new()),
            // `<me@x.test>`: a mail address, which only its brackets tell from a file.
            Tag::Link { link_type: LinkType::Email, dest_url, title, .. } => {
                Frame::Link(self.target(&format!("mailto:{dest_url}"), spot), Frame::title(&title), Vec::new())
            }
            Tag::Link { dest_url, title, .. } => {
                Frame::Link(self.target(&dest_url, spot), Frame::title(&title), Vec::new())
            }
            Tag::Image { dest_url, title, .. } => {
                Frame::Picture(self.picture(&dest_url, spot), Frame::title(&title), String::new(), spot)
            }
            Tag::HtmlBlock => {
                self.html(spot);
                Frame::Html
            }
            Tag::DefinitionList => Frame::Definitions(Vec::new()),
            Tag::DefinitionListTitle => Frame::Term(Vec::new()),
            Tag::DefinitionListDefinition => Frame::Meaning(Vec::new(), Vec::new()),
            Tag::TableHead | Tag::TableRow | Tag::MetadataBlock(_) => return,
        };
        self.open += usize::from(frame.nests());
        self.frames.push(frame);
    }

    /// Notes, once, that the file nests past the depth limit.
    fn deep(&mut self, spot: Spot) {
        if !self.flattened {
            self.flattened = true;
            self.notes.push(Diagnostic::on(spot.line, Problem::MarkdownDeep { limit: self.depth }));
        }
    }

    pub(super) fn html(&mut self, spot: Spot) {
        self.notes.push(spot.note(Problem::MarkdownHtml));
    }

    fn picture(&mut self, dest: &str, spot: Spot) -> Ref {
        let (target, refused) = self.from.picture(dest, spot);
        self.notes.extend(refused);
        target
    }

    fn target(&mut self, dest: &str, spot: Spot) -> Ref {
        let (target, refused) = self.from.read(dest, spot);
        self.notes.extend(refused);
        target
    }
}
