use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr as _;

use super::row::Row;

/// Cells that show a letter of what is searched for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    /// Which of the rows, how far in, and how many columns.
    pub row: usize,
    pub x: usize,
    pub wide: usize,
    /// Whether a place that has it begins here.
    pub starts: bool,
}

impl Mark {
    /// Letters that differ in case are the same.
    pub fn lower(text: &str) -> Vec<char> {
        text.chars().map(|letter| letter.to_lowercase().next().unwrap_or(letter)).collect()
    }

    /// Every cell of every place in these rows that has `text`, which may go over the end of a row but not of a line.
    pub fn all(rows: &[Row], text: &[char]) -> Vec<Self> {
        let mut marks = Vec::new();
        for line in rows.chunk_by(|a, b| a.line == b.line).scan(0, |first, line| {
            let at = *first;
            *first += line.len();
            Some((at, line))
        }) {
            Self::of(line, text, &mut marks);
        }
        marks
    }

    fn of((first, rows): (usize, &[Row]), text: &[char], marks: &mut Vec<Self>) {
        let mut letters = Vec::new();
        // The cells of each letter: all of a sign that is made of several is one.
        let mut cells = Vec::new();
        for (row, held) in rows.iter().enumerate() {
            for span in &held.spans {
                let mut x = span.x;
                for sign in span.text.graphemes(true) {
                    let cell = Self { row: first + row, x, wide: sign.width(), starts: false };
                    for letter in Self::lower(sign) {
                        letters.push(letter);
                        cells.push(cell);
                    }
                    x += cell.wide;
                }
            }
        }
        let found = letters.windows(text.len().max(1)).enumerate().filter(|(_, part)| *part == text);
        for (at, _) in found {
            let part = cells.iter().skip(at).take(text.len());
            marks.extend(part.enumerate().map(|(nth, cell)| Self { starts: nth == 0, ..*cell }));
        }
    }
}
