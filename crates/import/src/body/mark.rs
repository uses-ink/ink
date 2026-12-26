use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag as Part};

use super::edits::Edits;
use super::{Tag, Turn};
use crate::engine::Engine;

/// Something a program other than ink reads in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// `{{< figure >}}` of Hugo.
    Angled,
    /// `{{% notice %}}` of Hugo.
    Percent,
    /// `{% include %}` of Jekyll.
    Run,
    /// `{{ site.url }}` of Jekyll.
    Show,
    /// `{: .class }` of Jekyll's markdown.
    Attribute,
    /// `%% later %%` of Obsidian.
    Comment,
    /// `==loud==` of Obsidian.
    Pen,
}

impl Mark {
    fn sides(self) -> (&'static str, &'static str) {
        match self {
            Self::Angled => ("{{<", ">}}"),
            Self::Percent => ("{{%", "%}}"),
            Self::Run => ("{%", "%}"),
            Self::Show => ("{{", "}}"),
            Self::Attribute => ("{:", "}"),
            Self::Comment => ("%%", "%%"),
            Self::Pen => ("==", "=="),
        }
    }
}

/// One mark in a text: all of it, and what is between its sides.
#[derive(Debug, Clone)]
struct Found {
    mark: Mark,
    at: Range<usize>,
    inside: Range<usize>,
}

/// The marks of a text outside its code and formulas, one after the other.
struct Marks<'a> {
    text: &'a str,
    engine: Engine,
    /// Where nothing is a mark, in order.
    shut: std::iter::Peekable<std::vec::IntoIter<Range<usize>>>,
    done: usize,
}

impl<'a> Marks<'a> {
    fn of(engine: Engine, text: &'a str) -> Self {
        let mut marks = Self { text, engine, shut: Vec::new().into_iter().peekable(), done: 0 };
        marks.go(0);
        marks
    }

    /// Goes on from there, as if the text began there: what came before may have looked like code that never ends.
    fn go(&mut self, from: usize) {
        let rest = self.text.get(from..).unwrap_or_default();
        let shut = Parser::new_ext(rest, Options::ENABLE_MATH | Options::ENABLE_TABLES).into_offset_iter();
        let shut = shut.filter(|(event, _)| {
            let code = matches!(event, Event::Start(Part::CodeBlock(_)) | Event::Code(_));
            code || matches!(event, Event::InlineMath(_) | Event::DisplayMath(_))
        });
        let shut: Vec<Range<usize>> = shut.map(|(_, at)| at.start + from..at.end + from).collect();
        self.shut = shut.into_iter().peekable();
        self.done = from;
    }
}

impl Iterator for Marks<'_> {
    type Item = Found;

    fn next(&mut self) -> Option<Found> {
        loop {
            let rest = self.text.get(self.done..)?;
            let opens = self.engine.marks().iter().filter_map(|mark| Some((rest.find(mark.sides().0)?, *mark)));
            let (start, mark) = opens.min_by_key(|(start, _)| *start)?;
            let start = self.done + start;
            while self.shut.next_if(|shut| shut.end <= start).is_some() {}
            if let Some(shut) = self.shut.peek().filter(|shut| shut.start <= start) {
                self.done = shut.end;
                continue;
            }
            let (open, close) = mark.sides();
            let from = start + open.len();
            let Some(len) = self.text.get(from..).and_then(|rest| rest.find(close)) else {
                self.done = from;
                continue;
            };
            let inside = from..from + len;
            self.done = inside.end + close.len();
            return Some(Found { mark, at: start..self.done, inside });
        }
    }
}

/// A text with its marks turned.
#[derive(Debug)]
pub struct Turned {
    /// The text.
    pub text: String,
    /// Whether a block of code said more of how to be shown than markdown can.
    pub plainer: bool,
}

/// The text with every mark that has a counterpart in markdown turned into it.
pub fn turned(engine: Engine, text: &str) -> Turned {
    let mut edits = Edits::default();
    // Hugo takes how code is to be shown after the language of a fence too.
    let mut plainer = engine == Engine::Hugo
        && Parser::new(text).any(
            |event| matches!(event, Event::Start(Part::CodeBlock(CodeBlockKind::Fenced(info))) if info.contains('{')),
        );
    let mut marks = Marks::of(engine, text);
    while let Some(found) = marks.next() {
        let turn = engine.turn(found.mark, text.get(found.inside.clone()).unwrap_or_default());
        let whole = match turn {
            Turn::Leave => {
                // What closes it may open the next.
                marks.done = found.inside.start;
                continue;
            }
            Turn::Put(new) => {
                edits.put(found.at, new);
                continue;
            }
            Turn::Code(_) | Turn::Keep | Turn::Drop => Whole::from(text, &found),
        };
        // One that never ends stays, for the report to point at.
        let Some(whole) = whole else { continue };
        let inside = text.get(whole.inside.clone()).unwrap_or_default();
        let tag = || text.get(found.inside.clone()).and_then(Tag::read);
        plainer |= matches!(turn, Turn::Code(_)) && tag().is_some_and(|tag| tag.more());
        edits.put(
            whole.at.clone(),
            match turn {
                Turn::Code(lang) => whole.alone(text, &fenced(&lang, inside)),
                Turn::Keep => inside.to_owned(),
                _ => String::new(),
            },
        );
        marks.go(whole.at.end);
    }
    Turned { text: edits.made(text), plainer }
}

/// A mark that opens something, with all up to the one that ends it.
struct Whole {
    at: Range<usize>,
    inside: Range<usize>,
}

impl Whole {
    /// A block that is to take its place, on lines of its own: a fence in the middle of one is none.
    fn alone(&self, text: &str, block: &str) -> String {
        let begins = text.get(..self.at.start).is_none_or(|before| before.is_empty() || before.ends_with('\n'));
        let ends = text.get(self.at.end..).is_none_or(|after| after.is_empty() || after.starts_with(['\n', '\r']));
        [if begins { "" } else { "\n\n" }, block, if ends { "" } else { "\n\n" }].concat()
    }

    /// Looks for the end in the text itself: what is between may look like anything.
    fn from(text: &str, open: &Found) -> Option<Self> {
        let name = Tag::read(text.get(open.inside.clone())?)?.name;
        let (left, right) = open.mark.sides();
        let mut done = open.at.end;
        loop {
            let start = done + text.get(done..)?.find(left)?;
            let from = start + left.len();
            let inside = from..from + text.get(from..)?.find(right)?;
            let end = inside.end + right.len();
            if Tag::read(text.get(inside)?).is_some_and(|tag| tag.ends(&name)) {
                return Some(Self { at: open.at.start..end, inside: open.at.end..start });
            }
            done = from;
        }
    }
}

/// A block of code, its fence longer than any in it.
fn fenced(lang: &str, code: &str) -> String {
    let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.saturating_add(1).max(3));
    format!("{fence}{lang}\n{}\n{fence}", code.trim_matches('\n'))
}
