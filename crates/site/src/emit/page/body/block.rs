use look::structure;
use model::{Anchor, Block, Callout, Definition, Inline, Level, Link};
use unspliced::keyword::{Dir, Role};
use unspliced::{Class, Halt, Out, Render, Renderable, html};

use super::album::Album;
use super::cell::Cell;
use super::figure::Figure;
use super::listing::Listing;
use super::room::Room;
use super::{Inlines, Shown};
use crate::emit::flow::Flow;
use crate::emit::page::id::Part;

#[derive(Clone, Copy)]
pub struct Blocks<'a>(
    pub &'a [Block<Link>],
    pub &'a Shown<'a>,
    /// The way what they stand in reads.
    pub Flow,
);

impl Renderable for Blocks<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        for block in self.0 {
            self.block(block).render_to(out)?;
        }
        Ok(())
    }
}

impl<'a> Blocks<'a> {
    /// What sets a callout that warns apart, beside its word.
    fn alarm(kind: Callout) -> Option<Class> {
        matches!(kind, Callout::Warning | Callout::Caution).then_some(structure::ALARM)
    }

    /// The word over a callout.
    fn called(self, kind: Callout) -> &'static str {
        let words = self.1.words;
        match kind {
            Callout::Note => words.note,
            Callout::Tip => words.tip,
            Callout::Important => words.important,
            Callout::Warning => words.warning,
            Callout::Caution => words.caution,
        }
    }

    fn block(self, block: &'a Block<Link>) -> impl Render + 'a {
        let (shown, around) = (self.1, self.2);
        // A block that reads the other way says so, and what stands in it goes from there.
        let own = Flow::read(Flow::words(block)).unwrap_or(around);
        let turn = (own != around).then(|| own.dir());
        let opens = shown.opening.is_some_and(|first| std::ptr::eq(first, block));
        let initial = (opens && Flow::initial(Flow::words(block)) && Flow::tall(Flow::words(block)))
            .then_some(structure::INITIAL);
        let line = move |inlines: &'a [Inline<Link>]| Inlines(inlines, shown);
        html! {
            @match block {
                Block::Paragraph(inlines) => {
                    @if let Some(album) = Album::of(inlines, shown, around) { (album) } @else if let Some(figure) = Figure::of(inlines, shown, around) { (figure) } @else { p class=(initial) dir=[turn] { (line(inlines)) } }
                },
                Block::Plain(inlines) => { (line(inlines)) },
                Block::Heading { level, anchor, text } => { (Heading { level: *level, anchor, text, shown, turn }) },
                Block::Quote { callout: Some(kind), blocks } => {
                    blockquote.structure::CALLOUT role="note" class=(Self::alarm(*kind)) dir=[turn] { p { strong { (shown.voice.ink(shown.words, self.called(*kind))) } } (Blocks(blocks, shown, own)) }
                },
                Block::Quote { callout: None, blocks } => { blockquote dir=[turn] { (Blocks(blocks, shown, own)) } },
                Block::Code { lang, title, highlight, code } => {
                    (Listing { lang: lang.as_deref(), title: title.as_deref(), highlight, code, called: shown.words.code })
                },
                Block::List { start: Some(1), items } => { ol dir=[turn] { @for item in items { (Item(item, shown, own)) } } },
                Block::List { start: Some(start), items } => {
                    ol start=(*start) dir=[turn] { @for item in items { (Item(item, shown, own)) } }
                },
                Block::List { start: None, items } => { ul dir=[turn] { @for item in items { (Item(item, shown, own)) } } },
                Block::Table { align, head, rows } => {
                    @let stop = Room::table(head, rows).stop();
                    div.structure::WIDE tabindex=[stop] role=[stop.and(Some(Role::Group))] aria-label=[stop.and(Some(shown.words.table))] { table dir=[turn] {
                        thead { tr { @for (n, cell) in head.iter().enumerate() { th scope="col" class=(Cell::class(align, n)) { (line(cell)) } } } }
                        tbody {
                            @for row in rows {
                                tr { @for (n, cell) in row.iter().enumerate() { td class=(Cell::classes(align, n, cell)) { (line(cell)) } } }
                            }
                        }
                    } }
                },
                Block::Definitions(all) => {
                    dl dir=[turn] { @for Definition { term, meanings } in all {
                        dt { (line(term)) }
                        @for meaning in meanings { dd { (Blocks(meaning, shown, own)) } }
                    } }
                },
                Block::Rule => { hr; },
            }
        }
    }
}

/// A heading within a writing, whose title is the only one of the first level.
struct Heading<'a> {
    level: Level,
    anchor: &'a Anchor,
    text: &'a [Inline<Link>],
    shown: &'a Shown<'a>,
    turn: Option<Dir>,
}

impl Renderable for Heading<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { level, anchor, text, shown, turn } = *self;
        let id = || shown.scope.id(Part::Heading(anchor));
        // Named by its text alone: the link beside it would be read as part of the name.
        let label = shown.abroad.is_none().then(|| Inline::plain(text));
        let label = label.as_deref();
        let inside = html! { (Inlines(text, shown)) (Here(anchor, shown)) };
        match level {
            Level::One | Level::Two => html! { h2 id=(id()) dir=[turn] aria-label=[label] { (inside) } }.render_to(out),
            Level::Three => html! { h3 id=(id()) dir=[turn] aria-label=[label] { (inside) } }.render_to(out),
            Level::Four => html! { h4 id=(id()) dir=[turn] aria-label=[label] { (inside) } }.render_to(out),
            Level::Five => html! { h5 id=(id()) dir=[turn] aria-label=[label] { (inside) } }.render_to(out),
            Level::Six => html! { h6 id=(id()) dir=[turn] aria-label=[label] { (inside) } }.render_to(out),
        }
    }
}

/// The way to a heading, for whoever wants to send someone there. Readers of a feed are not on the page it leads to.
struct Here<'a>(&'a Anchor, &'a Shown<'a>);

impl Renderable for Here<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self(anchor, shown) = *self;
        if shown.abroad.is_some() {
            return Ok(());
        }
        html! { a.structure::ANCHOR href=(shown.scope.id(Part::Heading(anchor))) aria-label=(shown.words.anchor) {} }
            .render_to(out)
    }
}

struct Item<'a>(&'a model::Item<Link>, &'a Shown<'a>, Flow);

impl Renderable for Item<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self(item, shown, flow) = *self;
        html! {
            li {
                @if let Some(done) = item.task { (Task { done, item, shown, flow }) } @else { (Blocks(&item.blocks, shown, flow)) }
            }
        }
        .render_to(out)
    }
}

/// Something to do or done, whose first line names its box.
struct Task<'a> {
    done: bool,
    item: &'a model::Item<Link>,
    shown: &'a Shown<'a>,
    flow: Flow,
}

impl Renderable for Task<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { done, item, shown, flow } = *self;
        let (first, rest) = match item.blocks.split_first() {
            Some((Block::Plain(first) | Block::Paragraph(first), rest)) if Album::of(first, shown, flow).is_none() => {
                (first.as_slice(), rest)
            }
            _ => (&[][..], item.blocks.as_slice()),
        };
        html! {
            label { input type="checkbox" checked=(done) disabled; " " (Inlines(first, shown)) }
            (Blocks(rest, shown, flow))
        }
        .render_to(out)
    }
}
