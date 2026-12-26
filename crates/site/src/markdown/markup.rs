use std::collections::BTreeMap;

use model::{Diagnostic, Dropped, Mark, Problem};

use super::Spot;

/// A piece of HTML in markdown, for what it says to a reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Markup<'a> {
    /// Nothing: a comment, or the end of something.
    Silent,
    /// The line ends, which markdown says too.
    Break,
    /// Marked words begin here, by a tag with nothing in it but its name. Markdown takes no mark that touches both a letter and
    /// another sign, and none for a small letter in a word: there a tag says it.
    Opens(Mark),
    /// They end.
    Closes(Mark),
    /// Something ink leaves out, by the name of its tag.
    Lost(&'a str),
    /// Words that go on where a tag or a comment ends, which are a part of the HTML too.
    Words,
}

impl<'a> Markup<'a> {
    /// What a piece begins with, and what comes after that.
    fn next(html: &'a str) -> (Self, &'a str) {
        let past = |end: &str| html.split_once(end).map_or("", |(_, rest)| rest);
        if html.starts_with("<!--") {
            return (Self::Silent, past("-->"));
        }
        let Some(name) = html.strip_prefix('<') else { return (Self::Words, "") };
        if name.starts_with('/') {
            return (Self::Silent, past(">"));
        }
        // `<?php` and `<!doctype` have a sign before their name.
        let end = name.find(|c: char| !c.is_ascii_alphanumeric() && !"-?!".contains(c)).unwrap_or(name.len());
        match name.get(..end).unwrap_or_default() {
            name if name.eq_ignore_ascii_case("br") => (Self::Break, past(">")),
            name => (Self::Lost(name), ""),
        }
    }

    /// What one tag in a line says.
    pub fn tag(html: &'a str) -> Self {
        let inside = html.strip_prefix('<').and_then(|rest| rest.strip_suffix('>')).unwrap_or_default().trim_end();
        let (closes, name) = inside.strip_prefix('/').map_or((false, inside), |name| (true, name));
        match Self::mark(name) {
            Some(mark) if closes => Self::Closes(mark),
            Some(mark) => Self::Opens(mark),
            None => Self::next(html).0,
        }
    }

    /// The mark a tag of this name is for.
    fn mark(name: &str) -> Option<Mark> {
        Some(match name.to_ascii_lowercase().as_str() {
            "b" | "strong" => Mark::Strong,
            "i" | "em" => Mark::Emphasis,
            "s" | "del" => Mark::Strike,
            "sup" => Mark::Superscript,
            "sub" => Mark::Subscript,
            _ => return None,
        })
    }
}

/// The HTML left out of a text, one note for each tag: the places are often many, and what to do is the same.
#[derive(Debug, Default)]
pub struct Lost(BTreeMap<Option<String>, (Spot, usize)>);

impl Lost {
    /// Takes one more, at this place, if something of it is lost.
    pub fn add(&mut self, piece: Markup<'_>, spot: Spot) {
        let tag = match piece {
            Markup::Lost(name) => Some(name.to_ascii_lowercase()),
            Markup::Words => None,
            _ => return,
        };
        self.0.entry(tag).and_modify(|(_, more)| *more += 1).or_insert((spot, 0));
    }

    /// Takes the first thing a block of it loses, if it loses any.
    pub fn block(&mut self, html: &str, spot: Spot) {
        let mut rest = html.trim_start();
        while !rest.is_empty() {
            let (first, after) = Markup::next(rest);
            self.add(first, spot);
            rest = after.trim_start();
        }
    }

    /// What there is to say, in the order of the text.
    pub fn notes(self) -> Vec<Diagnostic> {
        let mut lost: Vec<_> = self.0.into_iter().collect();
        lost.sort_by_key(|(_, (spot, _))| (spot.line, spot.start));
        lost.into_iter().map(|(tag, (spot, more))| spot.note(Problem::MarkdownHtml(Dropped { tag, more }))).collect()
    }
}
