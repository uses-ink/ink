use std::ops::Range;

use icu_properties::props::{EastAsianWidth, EmojiPresentation, Script};
use icu_properties::{CodePointMapData, CodePointSetData};
use model::{Diagnostic, Problem};

/// Byte offsets to places in a file, for notes that say where.
pub struct Lines {
    starts: Vec<usize>,
    first: usize,
}

/// A place in a file: a line, counted from 1, and the bytes of it something covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// The line.
    pub line: usize,
    /// The first byte of the line it covers.
    pub start: usize,
    /// The byte after the last it covers on that line.
    pub end: usize,
}

impl Lines {
    /// The line index of `text`, whose first line is line `first` of its file; its end is on its last line.
    pub fn new(text: &str, first: usize) -> Self {
        let starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1).filter(|at| *at < text.len()))
            .collect();
        Self { starts, first }
    }

    /// Where a byte range of the text is: the line it starts on, and what of that line it covers.
    pub fn spot(&self, range: Range<usize>) -> Spot {
        let index = self.starts.partition_point(|&start| start <= range.start).saturating_sub(1);
        let begin = self.starts.get(index).copied().unwrap_or(0);
        let next = self.starts.get(index + 1).map_or(usize::MAX, |n| n.saturating_sub(1));
        Spot { line: index + self.first, start: range.start - begin, end: range.end.min(next).saturating_sub(begin) }
    }
}

/// The text of a file and its lines.
#[derive(Clone, Copy)]
pub struct Source<'a> {
    pub text: &'a str,
    pub lines: &'a Lines,
}

impl Source<'_> {
    /// Whether the line break at `range` stands for no space, as CSS Text has it: between two wide characters, of a
    /// script that puts nothing between its words. Korean puts spaces, and an emoji is no word.
    pub fn seamless(self, range: Range<usize>) -> bool {
        let marks = |c: char| matches!(c, '*' | '_' | '~' | '[' | ']' | '>' | ' ' | '\t' | '\r');
        let wide = |c: Option<char>| {
            c.is_some_and(|c| {
                matches!(
                    CodePointMapData::<EastAsianWidth>::new().get(c),
                    EastAsianWidth::Fullwidth | EastAsianWidth::Wide | EastAsianWidth::Halfwidth
                ) && CodePointMapData::<Script>::new().get(c) != Script::Hangul
                    && !CodePointSetData::new::<EmojiPresentation>().contains(c)
            })
        };
        let before = self.text.get(..range.start).and_then(|text| text.trim_end_matches(marks).chars().next_back());
        let after = self.text.get(range.end..).and_then(|text| text.trim_start_matches(marks).chars().next());
        wide(before) && wide(after)
    }

    /// The bytes `inner` of what is quoted at `range`, in the text. Lines are found one after another, since the text has
    /// the marks of a quote or the indent of an item before each. Nothing at the end is shown at the mark that ends it.
    pub fn within(self, range: Range<usize>, quoted: &str, inner: Range<usize>) -> Range<usize> {
        if inner.start == quoted.len() {
            let last = self.text.get(range.clone()).and_then(|typed| typed.char_indices().next_back());
            return last.map_or(range.start, |(at, _)| range.start + at)..range.end;
        }
        let whole = self.text.get(range.clone()).unwrap_or_default();
        let (mut typed, mut raw) = (0, 0);
        for line in quoted.split_inclusive('\n') {
            let words = line.trim_end_matches('\n');
            let Some(before) = whole.get(raw..).and_then(|rest| rest.find(words)) else { return range };
            raw += before;
            let end = typed + line.len();
            if inner.start < end {
                let start = range.start + raw + (inner.start - typed);
                return start..start + inner.end.min(end) - inner.start;
            }
            raw += words.len();
            typed = end;
        }
        range
    }
}

impl Spot {
    /// A note about what is here.
    pub fn note(self, problem: Problem) -> Diagnostic {
        Diagnostic::on(self.line, problem).within(self.start..self.end)
    }
}
