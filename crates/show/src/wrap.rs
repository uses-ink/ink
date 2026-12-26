use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr as _;

use crate::glyph;

/// Letters that look the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stretch<L> {
    /// How far in it is.
    pub x: usize,
    /// The letters.
    pub text: String,
    /// How they look, and where they lead.
    pub look: L,
    /// Whether it is never broken, however long it is.
    pub whole: bool,
}

impl<L: Clone> Stretch<L> {
    /// The most columns of what is only a mark before a word.
    const SIGN: usize = 4;

    /// Breaks what is said from `edge` on into rows of no more than `width`, after a word where that can be. It goes on in
    /// the last of `rows`.
    ///
    /// What is set in by blanks, or by the sign of a note, goes on under its first letter, where that leaves half the room.
    pub fn wrap(stretches: &[Self], edge: usize, width: usize, rows: &mut Vec<Vec<Self>>) {
        let blanks = stretches
            .iter()
            .flat_map(|stretch| stretch.text.chars())
            .take_while(|letter| *letter == ' ' || glyph::NOTE.contains(*letter))
            .count();
        let hung = edge + if edge + blanks < width / 2 { blanks } else { 0 };
        let mut last = rows.pop().unwrap_or_default();
        let mut x = edge;
        for stretch in stretches {
            let words: Vec<_> =
                if stretch.whole { vec![&*stretch.text] } else { stretch.text.split_inclusive(' ').collect() };
            for word in words {
                // A blank at the end of a row may stick out, as nobody sees it.
                let wide = word.trim_end().width();
                // A sign before a word that no row holds keeps it company.
                let signed = hung + wide > width && x <= edge + Self::SIGN;
                if x + wide > width && x > edge && !signed {
                    rows.push(std::mem::take(&mut last));
                    x = hung;
                }
                if stretch.whole || x + wide <= width {
                    last.push(stretch.at(x, word));
                    x += word.width();
                    continue;
                }
                // One wider than a whole row breaks after a hyphen of its own, and a part still wider wherever it has to.
                for part in word.split_inclusive('-') {
                    if x + part.trim_end().width() > width && x > hung {
                        rows.push(std::mem::take(&mut last));
                        x = hung;
                    }
                    for letter in part.graphemes(true) {
                        if x + letter.width() > width && x > hung {
                            rows.push(std::mem::take(&mut last));
                            x = hung;
                        }
                        last.push(stretch.at(x, letter));
                        x += letter.width();
                    }
                }
            }
        }
        rows.push(last);
    }

    /// These letters of it, so far in.
    fn at(&self, x: usize, text: &str) -> Self {
        Self { x, text: text.to_owned(), look: self.look.clone(), whole: self.whole }
    }
}
