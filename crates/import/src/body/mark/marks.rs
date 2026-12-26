use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag as Part};

use super::Mark;
use crate::body::Body;
use crate::engine::Program;

/// One mark in a text: all of it, and what is between its sides.
#[derive(Debug, Clone)]
pub struct Found {
    pub mark: Mark,
    pub at: Range<usize>,
    pub inside: Range<usize>,
}

impl Found {
    /// Whether it stands where kramdown reads what is said of a part of a text: in a line of its own, before the words of an item,
    /// or right after a mark that ends. After plain words it is words as well:
    /// <https://kramdown.gettalong.org/syntax.html#span-ials>
    pub fn follows(&self, text: &str) -> bool {
        let before = text.get(..self.at.start).unwrap_or_default();
        let line = before.rsplit_terminator('\n').next().filter(|_| !before.ends_with('\n')).unwrap_or_default();
        let near = line.chars().next_back().is_some_and(|c| !c.is_whitespace() && !c.is_alphanumeric());
        near || !line.contains(char::is_alphabetic)
    }
}

/// The marks of a text outside its code and formulas, one after the other.
pub struct Marks<'a> {
    text: &'a str,
    program: &'static dyn Program,
    /// Where nothing is a mark, in order.
    shut: std::iter::Peekable<std::vec::IntoIter<Range<usize>>>,
    pub done: usize,
    /// Where the next of each kind is, as far as it was looked for; none of those that are gone is ahead.
    ahead: Vec<(Mark, usize)>,
    /// How much may still be read again.
    left: usize,
}

impl<'a> Marks<'a> {
    /// Those `program` reads in it.
    pub fn of(program: &'static dyn Program, text: &'a str) -> Self {
        let shut = Vec::new().into_iter().peekable();
        let left = text.len().saturating_mul(Body::AGAIN);
        let mut marks = Self { text, program, shut, done: 0, ahead: Vec::new(), left };
        marks.read(0);
        marks
    }

    /// Goes on from there. When that is in what looked like code or a formula, it is read as if the text began there: what came
    /// before has turned out to be no part of it.
    pub fn go(&mut self, from: usize) {
        self.done = from;
        while self.shut.next_if(|shut| shut.end <= from).is_some() {}
        if self.shut.peek().is_some_and(|shut| shut.start < from) {
            let rest = self.text.len() - from;
            match self.left.checked_sub(rest) {
                Some(left) => {
                    self.left = left;
                    self.read(from);
                }
                None => self.done = self.text.len(),
            }
        }
    }

    fn read(&mut self, from: usize) {
        let rest = self.text.get(from..).unwrap_or_default();
        let shut = Parser::new_ext(rest, Options::ENABLE_MATH | Options::ENABLE_TABLES).into_offset_iter();
        let shut = shut.filter(|(event, _)| {
            let code = matches!(event, Event::Start(Part::CodeBlock(_)) | Event::Code(_));
            code || matches!(event, Event::InlineMath(_) | Event::DisplayMath(_))
        });
        let shut: Vec<Range<usize>> = shut.map(|(_, at)| at.start + from..at.end + from).collect();
        self.shut = shut.into_iter().peekable();
        self.done = from;
        self.ahead = self.program.marks().iter().map(|mark| (*mark, from)).collect();
    }
}

impl Iterator for Marks<'_> {
    type Item = Found;

    fn next(&mut self) -> Option<Found> {
        loop {
            let (text, done) = (self.text, self.done);
            // Each is looked for once, or a text full of one kind would be read to its end for every other.
            self.ahead.retain_mut(|(mark, at)| {
                if *at > done {
                    return true;
                }
                let found = text.get(done..).and_then(|rest| rest.find(mark.sides().0));
                *at = done + found.unwrap_or_default();
                found.is_some()
            });
            let (mark, start) = *self.ahead.iter().min_by_key(|(_, start)| *start)?;
            while self.shut.next_if(|shut| shut.end <= start).is_some() {}
            if let Some(shut) = self.shut.peek().filter(|shut| shut.start <= start) {
                self.done = shut.end;
                continue;
            }
            let (open, close) = mark.sides();
            let from = start + open.len();
            let rest = text.get(from..).unwrap_or_default();
            let Some(len) = rest.find(close) else {
                self.ahead.retain(|(other, _)| *other != mark);
                continue;
            };
            // Of those that open before one closes it is the last, or each of them would be read up to there.
            if let Some(last) = rest.get(..len).and_then(|inside| inside.rfind(open)) {
                let ahead = self.ahead.iter_mut().filter(|(other, _)| *other == mark);
                ahead.for_each(|(_, at)| *at = from + last);
                continue;
            }
            let inside = from..from + len;
            self.done = inside.end + close.len();
            return Some(Found { mark, at: start..self.done, inside });
        }
    }
}

#[cfg(test)]
mod tests {
    use strum::VariantArray as _;

    use super::Marks;
    use crate::engine::Engine;

    /// What is read again for each mark is what is in it, so all of these together say how much work a text is.
    #[test]
    fn no_text_is_read_again_for_each_mark_that_opens_in_it() {
        for engine in Engine::VARIANTS {
            for size in [25_000, 100_000] {
                for (open, close) in engine.program().marks().iter().map(|mark| mark.sides()) {
                    for part in [open.to_owned(), format!("{open} "), format!("{open} x "), format!("{open}{{{{ {{% ")]
                    {
                        for end in [close, "", "}} %} >}}"] {
                            let text = part.repeat(size / part.len()) + end;
                            let read: usize = Marks::of(engine.program(), &text).map(|found| found.at.len()).sum();
                            assert!(read <= text.len(), "{engine} reads {read} of {} for {part:?}", text.len());
                        }
                    }
                }
            }
        }
    }
}
