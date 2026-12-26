mod budget;
mod build;
mod code;
mod fence;
mod lines;
mod slip;
mod target;
#[cfg(test)]
mod tests;

use std::ops::Range;

use model::math::Notation;
use model::{Address, Diagnostic, Doc, Hash, Path};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

pub use code::{Code, Cuts};
pub use fence::Fence;
pub use lines::{Lines, Spot};
pub use target::{Ref, Written};

use build::{Bare, Builder};
use code::Codes;
use lines::Source;
use slip::Slips;

/// Markdown read into ink's own document: raw HTML dropped, links classified, the title found.
#[derive(Debug)]
pub struct Read {
    /// The document, its links not yet resolved.
    pub doc: Doc<Ref>,
    /// The text of a first-level heading that opened it, removed from the body.
    pub title: Option<String>,
    /// What was dropped or refused, by line.
    pub notes: Vec<Diagnostic>,
}

/// What a first-level heading that opens a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Title<'a> {
    /// The title of the file.
    Opening,
    /// The title again, when it says the same as this one, which the front matter gave; else a heading like others.
    Given(&'a str),
    /// A heading like others: the file has no title.
    None,
}

/// The markdown reader: `CommonMark` with GitHub's tables, footnotes, task lists, strikethrough and callouts, and
/// definition lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Markdown {
    /// How deep quotes, lists, links and marked text may nest; what is deeper is flattened, with a note.
    pub depth: usize,
    /// How many bytes of code are coloured in one file; what is past that is shown plain, with a note.
    pub code: usize,
    /// How many bytes of math are drawn in one file; what is past that is shown as written, with a note.
    pub math: usize,
    /// The language formulas are typed in.
    pub notation: Notation,
}

/// The markdown reader of one site, which knows where its links are relative to.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    /// How markdown is read.
    pub markdown: Markdown,
    /// The site.
    pub address: &'a Address,
    /// Whether drafts are read too, not only known to be some.
    pub drafts: bool,
    /// The most bytes of front matter it reads in one file.
    pub front: usize,
    /// The most bytes of one file it reads.
    pub text: usize,
    /// Where code is kept that was cut before.
    pub cuts: &'a dyn Cuts,
}

impl Reader<'_> {
    /// The same, for formulas typed in another language.
    #[must_use]
    pub fn typed(self, notation: Notation) -> Self {
        Self { markdown: Markdown { notation, ..self.markdown }, ..self }
    }

    /// Reads the text of the file at `path`, as [`Markdown::read`] does.
    #[must_use]
    pub fn read(self, path: &Path, text: &str, first: usize, title: Title<'_>) -> Read {
        self.markdown.read(Written { address: self.address, path }, text, first, title, self.cuts)
    }
}

impl Markdown {
    /// The markdown ink reads.
    #[must_use]
    pub fn options() -> Options {
        Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_SMART_PUNCTUATION
            | Options::ENABLE_GFM
            | Options::ENABLE_SUPERSCRIPT
            | Options::ENABLE_SUBSCRIPT
            | Options::ENABLE_MATH
            | Options::ENABLE_DEFINITION_LIST
    }

    /// Reads `text`, whose first line is line `first` of its file.
    #[must_use]
    pub fn read(self, from: Written<'_>, text: &str, first: usize, title: Title<'_>, cuts: &dyn Cuts) -> Read {
        let lines = Lines::new(text, first);
        let mut slips = Slips::new(text);
        let bare = Bare::new();
        let addresses: Vec<Range<usize>> = bare.all(text).map(|(range, _)| range).collect();
        let events: Vec<_> = Parser::new_ext(text, Self::options()).into_offset_iter().collect();
        let codes = Codes::new(cuts, Self::blocks(&events));
        let mut builder = Builder::new(from, Source { text, lines: &lines }, self, title, &bare, codes);
        for (event, range) in events {
            let escaped = range.start.checked_sub(1).is_some_and(|before| text.as_bytes().get(before) == Some(&b'\\'));
            let slipped = slips.see(&event, &range, escaped, &lines);
            let typed = || Self::kept(&addresses, text, &range);
            let event = match slips.option(&range).or_else(typed) {
                Some(dashes) if matches!(event, Event::Text(_)) => Event::Text(dashes.into()),
                _ => Self::price(&event, text, &range).map_or(event, |price| Event::Text(price.into())),
            };
            builder.event(event, range, escaped);
            builder.notes.extend(slipped);
        }
        builder.finish()
    }

    /// One hash for all blocks of code in a file, with what their fences say; `None` when it has none.
    fn blocks(events: &[(Event<'_>, Range<usize>)]) -> Option<Hash> {
        let mut blocks: Vec<(&str, String)> = Vec::new();
        let mut open = false;
        for (event, _) in events {
            match event {
                Event::Start(Tag::CodeBlock(kind)) => {
                    open = true;
                    let fence = if let CodeBlockKind::Fenced(fence) = kind { fence } else { "" };
                    blocks.push((fence, String::new()));
                }
                Event::End(TagEnd::CodeBlock) => open = false,
                Event::Text(text) if open => {
                    if let Some((_, block)) = blocks.last_mut() {
                        block.push_str(text);
                    }
                }
                _ => {}
            }
        }
        (!blocks.is_empty()).then(|| Hash::digest(&blocks))
    }

    /// The dashes, dots or quotes at `range` as they were typed, when an address holds them: they are part of where it
    /// leads.
    fn kept<'t>(addresses: &[Range<usize>], text: &'t str, range: &Range<usize>) -> Option<&'t str> {
        let next = addresses.partition_point(|address| address.end < range.end);
        addresses.get(next).filter(|address| address.start <= range.start)?;
        text.get(range.clone()).filter(|typed| typed.chars().all(|c| "-.'\"".contains(c)))
    }

    /// The text of what looks like a formula and is two prices, `$5-$10`: no digit follows the dollar that ends one, as in
    /// pandoc.
    fn price<'t>(event: &Event<'_>, text: &'t str, range: &Range<usize>) -> Option<&'t str> {
        let digit = |after: &str| after.starts_with(|c: char| c.is_ascii_digit());
        let prices = matches!(event, Event::InlineMath(_)) && text.get(range.end..).is_some_and(digit);
        prices.then(|| text.get(range.clone())).flatten()
    }
}
