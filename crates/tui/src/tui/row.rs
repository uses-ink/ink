use ansi_to_tui::IntoText as _;
use ratatui_core::style::Style;
use show::{Line, Page, Part, Set, Space, Text, glyph};
use unicode_segmentation::UnicodeSegmentation as _;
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
#[derive(Debug, Clone)]
pub struct Span {
    /// How far in it is.
    pub x: usize,
    pub text: String,
    pub style: Style,
    pub link: Option<String>,
}

impl Row {
    /// The most columns of what is only a mark before a word.
    const SIGN: usize = 4;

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
        let row = |first| Self { spans: Vec::new(), pick, first, here: first && here, line: 0 };
        let (mut rows, mut last) = (Vec::new(), row(true));
        for Part { edge, text } in parts {
            let mut x = edge;
            let spans = Span::of(&text);
            // What is set in by blanks, or by the sign of a note, goes on under its first letter, where that leaves half the room.
            let blanks = spans
                .iter()
                .flat_map(|span| span.text.chars())
                .take_while(|letter| *letter == ' ' || glyph::NOTE.contains(*letter))
                .count();
            let hung = edge + if edge + blanks < width / 2 { blanks } else { 0 };
            for span in spans {
                for word in span.text.split_inclusive(' ') {
                    // A blank at the end of a row may stick out, as nobody sees it.
                    let wide = word.trim_end().width();
                    // A sign before a word that no row holds keeps it company.
                    let signed = hung + wide > width && x <= edge + Self::SIGN;
                    if x + wide > width && x > edge && !signed {
                        rows.push(std::mem::replace(&mut last, row(false)));
                        x = hung;
                    }
                    if x + wide <= width {
                        let (style, to) = (span.style, span.link.clone());
                        last.spans.push(Span { x, text: word.to_owned(), style, link: to });
                        x += word.width();
                        continue;
                    }
                    // One wider than a whole row breaks after a hyphen of its own, and a part still wider wherever it has to.
                    for part in word.split_inclusive('-') {
                        let wide = part.trim_end().width();
                        if x + wide > width && x > hung {
                            rows.push(std::mem::replace(&mut last, row(false)));
                            x = hung;
                        }
                        for letter in part.graphemes(true) {
                            if x + letter.width() > width && x > hung {
                                rows.push(std::mem::replace(&mut last, row(false)));
                                x = hung;
                            }
                            // The style and where it leads, and never all of the text: there is one of these for each letter.
                            let (style, to) = (span.style, span.link.clone());
                            last.spans.push(Span { x, text: letter.to_owned(), style, link: to });
                            x += letter.width();
                        }
                    }
                }
            }
        }
        rows.push(last);
        rows
    }
}

impl Span {
    /// The spans of a text, where they are left out.
    fn of(text: &Text) -> Vec<Self> {
        match text {
            Text::Line(line) => Self::line(line),
            Text::Drawn(text) => {
                let lines = text.into_text().unwrap_or_else(|_| text.as_str().into()).lines;
                let span = |text: String, style| Self { x: 0, text, style, link: None };
                lines.into_iter().flatten().map(|it| span(it.content.into_owned(), it.style)).collect()
            }
        }
    }

    /// The spans of a line, each after the one before.
    pub fn line(line: &Line) -> Vec<Self> {
        let mut x = 0;
        let span = |words: &show::Words| {
            let text = words.text().to_owned();
            let style = words.tone().map(|tone| tone.style().into()).unwrap_or_default();
            x += text.width();
            Self { x: x - text.width(), text, style, link: words.link().map(ToString::to_string) }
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
