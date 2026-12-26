mod ends;
mod marks;

use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag as Part};

use super::edits::Edits;
use super::markup::hidden;
use super::{Body, Tag, Turn};
use ends::Ends;
use marks::Marks;

/// Something a program other than ink reads in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    /// `{::comment}` of the same, which `{:/comment}` or `{:/}` ends.
    Extension,
    /// `{# later #}` of Nunjucks.
    Aside,
    /// `{{/* later */}}` of the templates of Hugo, who shows it in a text as it is typed: whoever writes it there means to hide it.
    Remark,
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
            Self::Extension => ("{::", "}"),
            Self::Aside => ("{#", "#}"),
            Self::Remark => ("{{/*", "*/}}"),
            Self::Comment => ("%%", "%%"),
            Self::Pen => ("==", "=="),
        }
    }

    /// How one begins that ends another, when it does not begin like that one.
    fn ends(self) -> Option<&'static str> {
        (self == Self::Extension).then_some("{:/")
    }

    /// Whether it may hide words, wherever it stands but in code: these are read before formulas are, or keep a formula from being
    /// one.
    fn hides(self) -> bool {
        self.pairs() || self.remarks() || self == Self::Comment
    }

    /// Whether what is between its sides is the name of something to run, and what is given to it.
    fn calls(self) -> bool {
        self.pairs() || self.remarks() || self == Self::Show
    }

    /// Whether it is about the text, and calls nothing.
    pub fn remarks(self) -> bool {
        matches!(self, Self::Aside | Self::Remark)
    }

    /// Whether one may open what another closes.
    fn pairs(self) -> bool {
        matches!(self, Self::Angled | Self::Percent | Self::Run | Self::Extension)
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (open, close) = self.sides();
        write!(f, "{open} {close}")
    }
}

/// A text with its marks turned.
#[derive(Debug, Default)]
pub struct Turned {
    /// The text.
    pub text: String,
    /// Whether a block of code said more of how to be shown than markdown can.
    pub plainer: bool,
    /// What the marks call that stay as they are written: whether anybody was to see what is in them is not known.
    pub held: BTreeSet<String>,
    /// Where links went that lead to nothing in the folder, and are words now.
    pub loose: BTreeSet<String>,
}

/// The text with every mark that has a counterpart in markdown turned into it, with quotes in one another so deep.
pub fn turned(body: Body<'_>, deep: usize) -> Turned {
    let Body { program, text, front, .. } = body;
    let (mut edits, mut out) = (Edits::default(), Turned::default());
    // How code is to be shown stands after the language of a fence too.
    out.plainer = Parser::new(text)
        .any(|event| matches!(event, Event::Start(Part::CodeBlock(CodeBlockKind::Fenced(info))) if info.contains('{')));
    let (mut marks, mut ends) = (Marks::of(program, text), Ends::of(program.marks(), text));
    let (mut known, mut read, mut held) = (0, Vec::new(), Vec::new());
    while let Some(found) = marks.next() {
        if ends.taken(&found) {
            continue;
        }
        let called = text.get(found.inside.clone()).unwrap_or_default();
        let turn = match program.turn(found.mark, called) {
            Turn::Said(name) => front.says(&name).map_or(Turn::Leave, Turn::Put),
            Turn::Put(_) if found.mark == Mark::Attribute && !found.follows(text) => Turn::Leave,
            turn => turn,
        };
        if found.mark == Mark::Attribute {
            out.held.extend(hidden::all(&format!("<p {called}>")));
        }
        let inside = |end: &Range<usize>| text.get(found.at.end..end.start).unwrap_or_default();
        // A program may leave out some of what it shows as code.
        let code = matches!(turn, Turn::Code(_));
        let (at, new) = match (turn, ends.close(&found)) {
            (Turn::Put(new), _) => (found.at, new),
            (Turn::Under(line), Some(end)) => {
                edits.put(end.clone(), "\n\n".to_owned());
                ends.take(&end);
                (found.at, format!("**{line}**\n\n"))
            }
            (Turn::Quote(below), Some(end)) if deep > 0 => {
                let within = turned(Body { text: inside(&end), ..body }, deep - 1);
                out.plainer |= within.plainer;
                out.held.extend(within.held);
                let at = found.at.start..end.end;
                (at.clone(), alone(text, &at, &quoted(&within.text, indent(text, at.start), &below)))
            }
            (Turn::Code(code), Some(end)) => {
                out.plainer |= code.plainer;
                let at = found.at.start..end.end;
                let block = [code.above.as_str(), &fenced(&code.lang, inside(&end))].concat();
                (at.clone(), alone(text, &at, &block))
            }
            (Turn::Keep, Some(end)) => (found.at.start..end.end, inside(&end).to_owned()),
            (Turn::Drop, Some(end)) => (found.at.start..end.end, String::new()),
            _ => {
                // What closes it may open the next.
                marks.done = found.inside.start;
                let whole = ends.close(&found).map_or(found.at.end, |end| end.end);
                if found.mark.calls() && found.at.start >= known {
                    let name = Tag::read(called).filter(|_| !found.mark.remarks()).and_then(|tag| tag.told());
                    out.held.insert(name.unwrap_or_else(|| found.mark.to_string()));
                    // What is in it is held back with it.
                    known = whole;
                    held.push(found.at.start..whole);
                }
                continue;
            }
        };
        marks.go(at.end);
        read.extend((!code).then(|| at.clone()));
        edits.put(at, new);
    }
    out.held.extend(marks.open.iter().map(ToString::to_string));
    out.held.extend(ends.unread(program, text, &read, &held));
    out.text = edits.made(text);
    out
}

/// The blanks before a place, when nothing else is before it in its line.
fn indent(text: &str, at: usize) -> &str {
    let before = text.get(..at).unwrap_or_default();
    let line = before.get(before.rfind('\n').map_or(0, |end| end + 1)..).unwrap_or_default();
    if line.trim().is_empty() { line } else { "" }
}

/// A quote of lines behind `indent`, with a line below it.
fn quoted(text: &str, indent: &str, below: &str) -> String {
    let whole = [text.trim_matches('\n').trim_end(), below].join("\n\n");
    let line = |line: &str| format!("> {}", line.strip_prefix(indent).unwrap_or(line)).trim_end().to_owned();
    whole.trim_end().lines().map(line).collect::<Vec<_>>().join("\n")
}

/// A block that is to take the place of `at`, on lines of its own, for a fence in the middle of one is none; behind blanks, as in
/// a list, all of it is.
fn alone(text: &str, at: &Range<usize>, block: &str) -> String {
    let indent = indent(text, at.start);
    let begins =
        !indent.is_empty() || at.start == 0 || text.get(..at.start).is_some_and(|before| before.ends_with('\n'));
    let ends = text.get(at.end..).is_none_or(|after| after.is_empty() || after.starts_with(['\n', '\r']));
    let line = |line: &str| if line.starts_with(indent) { line.to_owned() } else { [indent, line].concat() };
    let whole = block.lines().map(line).collect::<Vec<_>>().join("\n");
    let whole = whole.strip_prefix(indent).unwrap_or(&whole);
    [if begins { "" } else { "\n\n" }, whole, if ends { "" } else { "\n\n" }].concat()
}

/// The mark around code: longer than any in it, and at least so long.
pub fn fence(code: &str, least: usize) -> String {
    let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    "`".repeat(if longest < least { least } else { longest.saturating_add(1) })
}

/// A block of code, its fence longer than any in it.
pub fn fenced(lang: &str, code: &str) -> String {
    let fence = fence(code, 3);
    format!("{fence}{lang}\n{}\n{fence}", code.trim_matches('\n'))
}
