use ansi_to_tui::IntoText as _;
use ratatui_core::style::Style;
use show::{Line, Page, Part, Set, Space, Stretch, Text};
use unicode_width::UnicodeWidthStr as _;

/// A line of the screen: one of a page, or as much of a longer one as goes beside each other.
#[derive(Debug, Default)]
pub struct Row {
    pub spans: Vec<Span>,
    pub pick: Option<usize>,
    /// Whether the line of the page begins here, and its picked row with it.
    pub first: bool,
    /// Whether this is where the eye is meant to start.
    pub here: bool,
    /// Which line of the page it is of.
    pub line: usize,
}

/// Letters that look the same.
pub type Span = Stretch<Look>;

/// How letters look, and where they lead.
#[derive(Debug, Clone)]
pub struct Look {
    pub style: Style,
    pub link: Option<String>,
}

impl Row {
    /// A page as rows, of which none is wider than the space.
    pub fn all(page: &Page, space: Space) -> Vec<Self> {
        let mut last = None;
        let rows = page.set(space).into_iter().enumerate().flat_map(|(nth, line)| {
            // A row one picks may be of several lines, and is marked at its first.
            let again = line.pick.is_some() && line.pick == last;
            last = line.pick;
            let mut rows = Self::wrap(line, space.width);
            rows.iter_mut().filter(|_| again).for_each(|row| row.first = false);
            for row in &mut rows {
                row.line = nth;
            }
            rows
        });
        rows.collect()
    }

    fn wrap(line: Set, width: usize) -> Vec<Self> {
        let Set { parts, pick, here } = line;
        let mut rows = Vec::new();
        for Part { edge, text } in parts {
            Stretch::wrap(&Self::spans(&text), edge, width, &mut rows);
        }
        if rows.is_empty() {
            rows.push(Vec::new());
        }
        let row = |(nth, spans)| Self { spans, pick, first: nth == 0, here: nth == 0 && here, line: 0 };
        rows.into_iter().enumerate().map(row).collect()
    }

    /// The spans of a text, where they are left out.
    fn spans(text: &Text) -> Vec<Span> {
        match text {
            Text::Line(line) => Self::line(line),
            Text::Drawn(text) => {
                let lines = text.into_text().unwrap_or_else(|_| text.as_str().into()).lines;
                let span = |text: String, style| Span { x: 0, text, look: Look { style, link: None }, whole: false };
                lines.into_iter().flatten().map(|it| span(it.content.into_owned(), it.style)).collect()
            }
        }
    }

    /// The spans of a line, each after the one before.
    pub fn line(line: &Line) -> Vec<Span> {
        let mut x = 0;
        let span = |words: &show::Words| {
            let text = words.text().to_owned();
            let style = words.tone().map(|tone| tone.style().into()).unwrap_or_default();
            x += text.width();
            let look = Look { style, link: words.link().map(ToString::to_string) };
            Span { x: x - text.width(), text, look, whole: false }
        };
        line.words().map(span).collect()
    }
}

#[cfg(test)]
mod tests {
    use show::{Page, Space};

    use super::Row;

    #[test]
    fn a_note_goes_on_beside_its_sign() {
        let page = Page::default().line("   \u{2570} nothing is at that address");
        let rows = Row::all(&page, Space { width: 28, few: false, blink: false });
        let starts = rows.iter().filter_map(|row| Some(row.spans.iter().find(|span| !span.text.trim().is_empty())?.x));
        assert_eq!(starts.collect::<Vec<_>>(), [5, 7]);
    }

    #[test]
    fn a_code_too_long_for_a_row_breaks_after_a_hyphen() {
        let page = Page::default().line("lopsidedly-confidingly-befriended-phoebe");
        let rows = Row::all(&page, Space { width: 40, few: false, blink: false });
        let text = |row: &Row| row.spans.iter().map(|span| span.text.as_str()).collect::<String>();
        assert_eq!(rows.iter().map(text).collect::<Vec<_>>(), ["lopsidedly-confidingly-befriended-", "phoebe"]);
        let marked = Page::default().line("+ lopsidedly-confidingly-befriended-phoebe");
        let rows = Row::all(&marked, Space { width: 40, few: false, blink: false });
        assert_eq!(rows.iter().map(text).collect::<Vec<_>>(), ["+ lopsidedly-confidingly-befriended-", "phoebe"]);
    }
}
