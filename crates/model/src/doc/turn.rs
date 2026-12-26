use super::{Block, Called, Cite, Definition, Doc, Footnote, Inline, Item};

/// What changes in a document from one stage to the next: what its links point at, what its footnote
/// references hold. All else is carried over as it is.
pub trait Turn<T, N> {
    /// What a link points at afterwards.
    type Target;
    /// What a footnote reference holds afterwards.
    type Note;

    /// Turns what a link or a picture points at.
    fn target(&mut self, target: T) -> Self::Target;
    /// What the link whose target was just turned is called, when nothing in it says and it has no name yet.
    fn name(&mut self) -> Option<Called> {
        None
    }
    /// Turns what a footnote reference holds.
    fn note(&mut self, note: N) -> Self::Note;
}

/// Turns the targets of links and leaves footnotes alone.
struct Targets<F>(F);

impl<T, U, N, F: FnMut(T) -> U> Turn<T, N> for Targets<F> {
    type Target = U;
    type Note = N;

    fn target(&mut self, target: T) -> U {
        (self.0)(target)
    }

    fn note(&mut self, note: N) -> N {
        note
    }
}

impl<T> Doc<T> {
    /// The same document with every link target turned into a `U`, in reading order.
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Doc<U> {
        self.turned(&mut Targets(f))
    }

    /// The same document after `turn`, in reading order.
    pub fn turned<V: Turn<T, Cite, Note = Cite>>(self, turn: &mut V) -> Doc<V::Target> {
        let blocks = Block::turned(self.blocks, turn);
        let note = |note: Footnote<T>| Footnote { label: note.label, blocks: Block::turned(note.blocks, turn) };
        Doc { blocks, notes: self.notes.into_iter().map(note).collect() }
    }
}

impl<T, N> Block<T, N> {
    /// These blocks after `turn`, in reading order.
    pub fn turned<V: Turn<T, N>>(blocks: Vec<Self>, turn: &mut V) -> Vec<Block<V::Target, V::Note>> {
        blocks.into_iter().map(|block| block.turn(turn)).collect()
    }

    fn turn<V: Turn<T, N>>(self, turn: &mut V) -> Block<V::Target, V::Note> {
        match self {
            Self::Paragraph(line) => Block::Paragraph(Inline::turned(line, turn)),
            Self::Plain(line) => Block::Plain(Inline::turned(line, turn)),
            Self::Heading { level, anchor, text } => Block::Heading { level, anchor, text: Inline::turned(text, turn) },
            Self::Quote { callout, blocks } => Block::Quote { callout, blocks: Self::turned(blocks, turn) },
            Self::Code { lang, title, highlight, code } => Block::Code { lang, title, highlight, code },
            Self::Definitions(all) => {
                let one = |one: Definition<T, N>| {
                    let term = Inline::turned(one.term, turn);
                    let meanings = one.meanings.into_iter().map(|blocks| Self::turned(blocks, turn)).collect();
                    Definition { term, meanings }
                };
                Block::Definitions(all.into_iter().map(one).collect())
            }
            Self::List { start, items } => {
                let item = |item: Item<T, N>| Item { task: item.task, blocks: Self::turned(item.blocks, turn) };
                Block::List { start, items: items.into_iter().map(item).collect() }
            }
            Self::Table { align, head, rows } => {
                let mut row = |cells: Vec<Vec<Inline<T, N>>>| -> Vec<_> {
                    cells.into_iter().map(|cell| Inline::turned(cell, turn)).collect()
                };
                Block::Table { align, head: row(head), rows: rows.into_iter().map(row).collect() }
            }
            Self::Rule => Block::Rule,
        }
    }
}

impl<T, N> Inline<T, N> {
    fn turned<V: Turn<T, N>>(line: Vec<Self>, turn: &mut V) -> Vec<Inline<V::Target, V::Note>> {
        line.into_iter().map(|inline| inline.turn(turn)).collect()
    }

    fn turn<V: Turn<T, N>>(self, turn: &mut V) -> Inline<V::Target, V::Note> {
        match self {
            Self::Text(text) => Inline::Text(text),
            Self::Code(text) => Inline::Code(text),
            Self::Math(formula) => Inline::Math(formula),
            Self::Marked(mark, inner) => Inline::Marked(mark, Self::turned(inner, turn)),
            Self::Link { target, title, name, text } => {
                let target = turn.target(target);
                Inline::Link { target, title, name: name.or_else(|| turn.name()), text: Self::turned(text, turn) }
            }
            Self::Picture { target, alt, title } => Inline::Picture { target: turn.target(target), alt, title },
            Self::Break => Inline::Break,
            Self::Note(note) => Inline::Note(turn.note(note)),
        }
    }
}
