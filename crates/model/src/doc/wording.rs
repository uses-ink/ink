use super::{Block, Doc, Inline, Link};
use crate::Wording;

/// The words of a document, a line for each run of text that a page shows in one block. What ink puts between words, as
/// the number of a footnote or a drawn formula, ends a line.
#[derive(Default)]
struct Lines {
    text: String,
    pictures: String,
}

impl Lines {
    fn run(&mut self, line: &[Inline<Link>]) {
        let mut open = String::new();
        for inline in Inline::deep(line) {
            match inline {
                Inline::Text(text) | Inline::Code(text) => open.push_str(text),
                Inline::Picture { target, alt, title } => {
                    Self::end(&mut self.text, &mut open);
                    Self::end(&mut self.pictures, &mut alt.clone());
                    // One that is not there is only its words.
                    let caption = title.as_ref().filter(|_| !matches!(target, Link::Gone));
                    Self::end(&mut self.pictures, &mut caption.cloned().unwrap_or_default());
                }
                Inline::Math(_) | Inline::Break | Inline::Note(_) => Self::end(&mut self.text, &mut open),
                Inline::Marked(..) | Inline::Link { .. } => {}
            }
        }
        Self::end(&mut self.text, &mut open);
    }

    /// Adds a line with spaces as a page shows them, unless it says nothing.
    fn end(lines: &mut String, open: &mut String) {
        let before = lines.len();
        for word in open.split_ascii_whitespace() {
            if lines.len() > before {
                lines.push(' ');
            }
            lines.push_str(word);
        }
        if lines.len() > before {
            lines.push('\n');
        }
        open.clear();
    }

    /// Adds the lines of a block of code, whose spaces a page keeps.
    fn code(&mut self, code: &str) {
        for line in code.lines().map(str::trim).filter(|line| !line.is_empty()) {
            self.text.extend(line.chars().map(|letter| if letter.is_ascii_control() { ' ' } else { letter }));
            self.text.push('\n');
        }
    }
}

impl From<&Doc<Link>> for Wording {
    fn from(doc: &Doc<Link>) -> Self {
        let mut lines = Lines::default();
        for block in doc.all() {
            block.lines().for_each(|line| lines.run(line));
            if let Block::Code { title, code, .. } = block {
                Lines::end(&mut lines.text, &mut title.clone().unwrap_or_default());
                lines.code(&code.iter().map(|piece| piece.text.as_str()).collect::<String>());
            }
        }
        let Lines { mut text, pictures } = lines;
        if !pictures.is_empty() {
            text.extend([Self::PICTURES, "\n", &pictures]);
        }
        text.into()
    }
}
