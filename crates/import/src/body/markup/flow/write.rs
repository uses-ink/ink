use html5gum::HtmlString;

use super::{Flow, Open};
use crate::body::mark::fenced;
use crate::body::markup::Given;
use crate::body::markup::around::{Around, Near};
use crate::body::markup::part::Part;
use crate::body::markup::table::Table;
use crate::body::markup::words::Words;

/// Where a line of text ends before its block does.
const BREAK: &str = "\\\n";

impl Flow<'_> {
    pub(super) fn close(&mut self, name: &HtmlString, start: usize, end: usize) {
        if let Some(open) = self.open.iter().rposition(|open| open.name == *name) {
            let after = self.html.get(end..).and_then(Near::next);
            self.unmark(open, after, true);
        }
        match Part::of(name, &Given::new()) {
            Part::Block | Part::Said(_) => self.end(),
            Part::Heading(level) => {
                self.unmark(0, None, true);
                let words = std::mem::take(&mut self.line).replace(BREAK, " ");
                if !words.trim().is_empty() {
                    self.add(&format!("{} {}", "#".repeat(level), words.trim()));
                }
            }
            Part::List(_) => {
                self.end();
                self.blocks.listed();
            }
            Part::Item | Part::Quote => {
                self.end();
                self.blocks.close();
            }
            Part::Pre(_) => self.pre(),
            Part::Cell(..) | Part::Row => self.fill(),
            Part::Table => self.table(end),
            Part::Odd => self.keep(start, end),
            _ => {}
        }
    }

    /// Takes words, each run of blanks as one.
    pub(super) fn words(&mut self, words: &str) {
        if let Some((_, code)) = &mut self.pre {
            code.push_str(words);
            return;
        }
        let blank = |c: char| c.is_ascii_whitespace();
        let begins = words.starts_with(blank) && !self.line.is_empty() && !self.line.ends_with(blank);
        let one = words.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
        if begins {
            self.line.push(' ');
        }
        // In code nothing is a mark.
        let code = self.open.iter().any(|open| open.around == Around::Code);
        self.line += &if code { one.clone() } else { Words(&one).to_string() };
        if !one.is_empty() && words.ends_with(blank) {
            self.line.push(' ');
        }
    }

    pub(super) fn breaks(&mut self) {
        match &mut self.pre {
            Some((_, code)) => code.push('\n'),
            // A row of a table is one line, and `<br>` is how one breaks in it.
            None => self.line += if self.cell() { "<br>" } else { BREAK },
        }
    }

    /// Opens a mark, but for one that is open already: words are not marked twice.
    pub(super) fn mark(&mut self, name: HtmlString, around: Around) {
        if !matches!(around, Around::Mark(..)) || self.open.iter().all(|open| open.around != around) {
            self.open.push(Open { name, around, at: self.line.len(), said: false });
        }
    }

    /// Closes the marks that are open from this one on, the last first, with `after` right behind them; for good, or only up to
    /// the next line.
    fn unmark(&mut self, from: usize, after: Option<char>, good: bool) {
        for Open { around, at, said, .. } in self.open.split_off(from.min(self.open.len())).into_iter().rev() {
            let words = self.line.split_off(at.min(self.line.len()));
            self.line += &match &around {
                Around::Link(to) if good && !said && words.trim().is_empty() => [&words, &*to.bare()].concat(),
                around => around.wrap(&words, Near(Near::last(&self.line), after)),
            };
        }
    }

    /// Ends the last paragraph, and all marks for good.
    pub(super) fn close_all(&mut self) {
        self.unmark(0, None, true);
        self.end();
    }

    /// Whether a cell of a table is open.
    fn cell(&self) -> bool {
        self.table.as_ref().is_some_and(Table::open)
    }

    /// Ends a paragraph. Marks that go on open again in the next.
    pub(super) fn end(&mut self) {
        if self.line.is_empty() {
            return;
        }
        let mut open = self.open.clone();
        for open in &mut open {
            open.said |= self.line.get(open.at..).is_some_and(|words| !words.trim().is_empty());
        }
        self.unmark(0, None, false);
        self.open = open;
        if !self.cell() {
            let line = std::mem::take(&mut self.line);
            let lines: Vec<String> = Self::trimmed(&line).split(BREAK).map(Words::opening).collect();
            self.add(&lines.join(BREAK));
        } else if !self.line.is_empty() && !self.line.ends_with(' ') {
            self.line.push(' ');
        }
        for open in &mut self.open {
            open.at = self.line.len();
        }
    }

    /// A line without the blanks and ends of lines around it.
    fn trimmed(mut line: &str) -> &str {
        loop {
            let less = line.trim_matches(' ');
            let less = less.strip_prefix(BREAK).unwrap_or(less);
            let less = less.strip_suffix(BREAK).unwrap_or(less);
            if less == line {
                return line;
            }
            line = less;
        }
    }

    /// Adds a block, or its words to the cell that is open.
    pub(super) fn add(&mut self, block: &str) {
        if block.is_empty() {
        } else if self.cell() {
            self.line += &block.replace(BREAK, "<br>").replace('\n', " ");
        } else {
            self.blocks.add(block);
        }
    }

    /// Leaves a piece of the HTML as it is, apart from the rest.
    pub(super) fn keep(&mut self, start: usize, end: usize) {
        self.end();
        let html = self.html.get(start..end).unwrap_or_default().trim().to_owned();
        self.add(&html);
    }

    /// Ends words with all their blanks.
    pub(super) fn pre(&mut self) {
        let Some((lang, code)) = self.pre.take() else { return };
        if self.cell() {
            let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
            self.line += &Around::Code.wrap(&code, Near::default());
        } else if !code.trim().is_empty() {
            self.add(&fenced(&lang, &code));
        }
    }

    /// Ends the cell that is open.
    pub(super) fn fill(&mut self) {
        self.pre();
        if self.cell() {
            self.end();
            let words = std::mem::take(&mut self.line);
            self.table.iter_mut().for_each(|table| table.fill(words.trim().to_owned()));
        }
    }

    /// Ends the table, which stays as written when markdown cannot hold it.
    pub(super) fn table(&mut self, end: usize) {
        self.fill();
        self.end();
        let Some(table) = self.table.take() else { return };
        if table.tall {
            self.keep(table.start, end);
        } else if let Some(cells) = table.loose() {
            for cell in cells {
                self.add(&cell.replace("<br>", BREAK));
            }
        } else {
            self.add(&table.to_string());
        }
    }
}
