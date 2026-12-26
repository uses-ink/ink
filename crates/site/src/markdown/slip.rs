use std::ops::Range;

use memchr::memmem;
use model::{Diagnostic, Foreign, Problem};
use pulldown_cmark::{CodeBlockKind, Event, Tag, TagEnd};
use strum::VariantArray;

use super::Lines;

/// Looks for what a writer probably did not mean, which markdown takes for plain text or for code: it reads the
/// source beside the events, since they no longer say how something was written.
pub struct Slips<'a> {
    text: &'a str,
    /// Where it ends, blank lines after it left out.
    end: usize,
    /// Text without anything between that markdown took for something.
    run: Range<usize>,
    /// Whether what is read now is code.
    code: bool,
    /// What opens somewhere in the text and was not noted yet: once a file is enough to know.
    left: Vec<Sought>,
}

/// One thing looked for.
#[derive(Debug, Clone, Copy)]
enum Sought {
    /// A mark of another program, which only shows as written.
    Foreign(Foreign),
    /// `[words](my file.md)`, which some editors take for a link.
    Spaced,
}

impl Sought {
    fn all() -> impl Iterator<Item = Self> {
        Foreign::VARIANTS.iter().map(|&foreign| Self::Foreign(foreign)).chain([Self::Spaced])
    }

    /// What it opens with, and what it closes with.
    fn marks(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Foreign(foreign) => foreign.marks(),
            Self::Spaced => &[("](", ")")],
        }
    }
}

impl<'a> Slips<'a> {
    /// Nothing seen yet of `text`.
    pub fn new(text: &'a str) -> Self {
        let opens = |mark: &str| memmem::find(text.as_bytes(), mark.as_bytes()).is_some();
        let left = Sought::all().filter(|sought| sought.marks().iter().any(|(open, _)| opens(open)));
        Self { text, end: text.trim_end().len(), run: 0..0, code: false, left: left.collect() }
    }

    /// Takes an event found at `range`; `escaped` when a backslash is before it.
    pub fn see(&mut self, event: &Event<'_>, range: &Range<usize>, escaped: bool, lines: &Lines) -> Vec<Diagnostic> {
        match event {
            Event::Text(_) | Event::SoftBreak if !self.code => {
                if !escaped && range.start == self.run.end {
                    self.run.end = range.end;
                    return Vec::new();
                }
                let notes = self.look(lines);
                // An escaped character is itself and opens nothing.
                self.run = range.start + usize::from(escaped)..range.end;
                return notes;
            }
            Event::Start(Tag::CodeBlock(_)) => self.code = true,
            Event::End(TagEnd::CodeBlock) => self.code = false,
            _ => {}
        }
        let mut notes = self.look(lines);
        if let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) = event
            && self.open(range)
        {
            notes.push(lines.spot(range.clone()).note(Problem::MarkdownOpen));
        }
        notes
    }

    /// What is foreign in the text that ends here.
    pub fn look(&mut self, lines: &Lines) -> Vec<Diagnostic> {
        let run = std::mem::replace(&mut self.run, 0..0);
        let Some(text) = self.text.get(run.clone()) else { return Vec::new() };
        let mut notes = Vec::new();
        let whole = self.text;
        self.left.retain(|&sought| {
            let found = sought.marks().iter().find_map(|&marks| Self::find(sought, text, marks));
            let place = found.map(|found| run.start + found.start..run.start + found.end);
            notes.extend(place.clone().map(|place| {
                let problem = match sought {
                    Sought::Foreign(foreign) => Problem::MarkdownForeign(foreign),
                    Sought::Spaced => Problem::MarkdownSpaced(Self::bracketed(whole, &place)),
                };
                lines.spot(place).note(problem)
            }));
            place.is_none()
        });
        notes
    }

    /// Goes from one end to the next, so that no byte is read more than a few times.
    fn find(sought: Sought, text: &str, (open, close): (&str, &str)) -> Option<Range<usize>> {
        let mut from = 0;
        loop {
            let first = from + memmem::find(text.get(from..)?.as_bytes(), open.as_bytes())? + open.len();
            let end = first + memmem::find(text.get(first..)?.as_bytes(), close.as_bytes())?;
            // The last that opens before an end is the one it ends.
            let start = first
                + memmem::rfind(text.get(first..end)?.as_bytes(), open.as_bytes()).map_or(0, |at| at + open.len());
            let inside = text.get(start..end)?;
            // Words in brackets after words in brackets are prose, unless they name a file.
            let named = || inside.contains(' ') && inside.contains(['.', '/']) && !inside.contains('\n');
            // Percent signs after a word are only that: 50%%.
            let starts =
                || text.get(..start - open.len()).is_some_and(|before| !before.ends_with(char::is_alphanumeric));
            // A dollar before a digit ends no formula, and none has a space at its ends.
            let formula = || {
                let after = text.get(end + close.len()..).unwrap_or_default();
                inside.trim() == inside && !after.starts_with(|c: char| c.is_ascii_digit()) && !Self::even(inside)
            };
            // Two equal signs with space around them compare: a == b == c.
            let pen = || !inside.is_empty() && inside.trim() == inside && !inside.contains(['\n', '=']);
            let meant = match sought {
                Sought::Foreign(Foreign::Highlight | Foreign::Stars) => pen(),
                Sought::Foreign(Foreign::Comment) => starts(),
                Sought::Foreign(Foreign::Braces) => formula(),
                Sought::Spaced => named(),
                Sought::Foreign(Foreign::Wikilink | Foreign::Template) => true,
                // The builder sees these, in the heading or the quote; they have no marks to be found by.
                Sought::Foreign(Foreign::Anchor | Foreign::Callout) => false,
            };
            if meant {
                return Some(start - open.len()..end + close.len());
            }
            from = end;
        }
    }

    /// The link or picture whose `](name)` is at `at`, with `<` and `>` around the name and its title and words kept:
    /// only the name in them when the rest cannot be written anew.
    fn bracketed(text: &str, at: &Range<usize>) -> String {
        let inside = text.get(at.clone()).and_then(|found| found.strip_prefix("](")?.strip_suffix(')'));
        let inside = inside.unwrap_or_default();
        let title = ['"', '\'']
            .into_iter()
            .filter(|&quote| inside.ends_with(quote))
            .find_map(|quote| inside.find(&format!(" {quote}")));
        let (name, title) = inside.split_at_checked(title.unwrap_or(inside.len())).unwrap_or((inside, ""));
        let target = format!("<{}>{title}", name.trim_end());
        match Self::words(text.get(..at.start).unwrap_or_default()) {
            Some(words) => format!("{words}]({target})"),
            None => format!("({target})"),
        }
    }

    /// The `[words` that `before` ends with, on one line; none when what opens them is not found before a blank line,
    /// or a line of them is quoted.
    fn words(before: &str) -> Option<String> {
        let paragraph = before.rfind("\n\n").and_then(|blank| before.get(blank..)).unwrap_or(before);
        let mut depth = 0_usize;
        let (open, _) = paragraph.char_indices().rev().find(|&(_, c)| match c {
            ']' => {
                depth += 1;
                false
            }
            '[' if depth == 0 => true,
            '[' => {
                depth -= 1;
                false
            }
            _ => false,
        })?;
        let open = if paragraph.get(..open)?.ends_with('!') { open - 1 } else { open };
        let mut lines = paragraph.get(open..)?.lines().map(str::trim);
        let first = lines.next()?.to_owned();
        lines.try_fold(first, |words, line| (!line.starts_with('>')).then(|| words + " " + line))
    }

    /// Whether every brace has its other one.
    fn even(text: &str) -> bool {
        let depth = text.bytes().try_fold(0_usize, |depth, byte| match byte {
            b'{' => Some(depth + 1),
            b'}' => depth.checked_sub(1),
            _ => Some(depth),
        });
        depth == Some(0)
    }

    /// Whether a fence is never closed, so that all to the end of the file is code.
    fn open(&self, range: &Range<usize>) -> bool {
        if range.end < self.end {
            return false;
        }
        let mut inside = self.text.get(range.clone()).unwrap_or_default().trim_end().lines();
        let Some(first) = inside.next().map(str::trim_start) else { return false };
        let fence = first.len() - first.trim_start_matches(['`', '~']).len();
        let closes = |line: &str| {
            let line = line.trim_start_matches([' ', '\t', '>']);
            line.len() >= fence && line.chars().all(|c| first.starts_with(c))
        };
        !inside.next_back().is_some_and(closes)
    }

    /// The dashes at `range` as they were typed, when they open an option: `--last` is no dash and a word.
    pub fn option(&self, range: &Range<usize>) -> Option<&'a str> {
        let dashes = self.text.get(range.clone()).filter(|&dashes| dashes == "--")?;
        let before = self.text.get(..range.start)?.chars().next_back();
        let after = self.text.get(range.end..)?.chars().next();
        let opens = before.is_none_or(|c| c.is_whitespace() || "([\"'".contains(c));
        (opens && after.is_some_and(char::is_alphanumeric)).then_some(dashes)
    }
}
