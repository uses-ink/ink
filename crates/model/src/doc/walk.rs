use super::{Block, Formula, Inline};

impl<T, N> Block<T, N> {
    /// These blocks and every block inside them, in reading order.
    pub fn deep(blocks: &[Self]) -> impl Iterator<Item = &Self> {
        let mut stack: Vec<&Self> = blocks.iter().rev().collect();
        std::iter::from_fn(move || {
            let block = stack.pop()?;
            match block {
                Self::Quote { blocks, .. } => stack.extend(blocks.iter().rev()),
                Self::List { items, .. } => stack.extend(items.iter().rev().flat_map(|item| item.blocks.iter().rev())),
                Self::Definitions(all) => {
                    stack.extend(all.iter().rev().flat_map(|one| one.meanings.iter().rev().flatten().rev()));
                }
                _ => {}
            }
            Some(block)
        })
    }

    /// The runs of text this block itself holds: one for a paragraph or a heading, one per cell for a table, one per
    /// term of definitions.
    pub fn lines(&self) -> impl Iterator<Item = &[Inline<T, N>]> {
        let (one, cells, terms) = match self {
            Self::Plain(line) | Self::Paragraph(line) | Self::Heading { text: line, .. } => (Some(line), None, None),
            Self::Table { head, rows, .. } => (None, Some(head.iter().chain(rows.iter().flatten())), None),
            Self::Definitions(all) => (None, None, Some(all.iter().map(|one| &one.term))),
            Self::Quote { .. } | Self::Code { .. } | Self::List { .. } | Self::Rule => (None, None, None),
        };
        let held = one.into_iter().chain(cells.into_iter().flatten());
        held.chain(terms.into_iter().flatten()).map(Vec::as_slice)
    }
}

impl<T, N> Inline<T, N> {
    /// These inlines and every inline inside them, in reading order.
    pub fn deep(line: &[Self]) -> impl Iterator<Item = &Self> {
        let mut stack: Vec<&Self> = line.iter().rev().collect();
        std::iter::from_fn(move || {
            let inline = stack.pop()?;
            if let Self::Marked(_, inner) | Self::Link { text: inner, .. } = inline {
                stack.extend(inner.iter().rev());
            }
            Some(inline)
        })
    }

    /// Whether some inlines have words of their own: what a picture shows is not one.
    #[must_use]
    pub fn says(line: &[Self]) -> bool {
        Self::deep(line).any(|inline| match inline {
            Self::Text(text) | Self::Code(text) | Self::Math(Formula { typed: text, .. }) => !text.trim().is_empty(),
            _ => false,
        })
    }

    /// The text of some inlines with every mark removed.
    #[must_use]
    pub fn plain(line: &[Self]) -> String {
        Self::deep(line)
            .map(|inline| match inline {
                Self::Text(text)
                | Self::Code(text)
                | Self::Picture { alt: text, .. }
                | Self::Math(Formula { typed: text, .. }) => text.as_str(),
                Self::Break => " ",
                Self::Marked(..) | Self::Link { .. } | Self::Note(_) => "",
            })
            .collect()
    }
}
