//! A line in less room than it takes.

use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthStr as _;

use super::{Line, Own, Words};

impl Line {
    /// It in `most` columns: as it is where it is no wider, or else the first of its shorter forms that is; the last of
    /// them is cut in the middle, with a mark where letters are left out.
    #[must_use]
    pub fn cut(&self, most: usize) -> Self {
        let wide = self.width();
        if wide <= most {
            return self.clone();
        }
        if let Some(shorter) = &self.1 {
            return shorter.cut(most);
        }
        let (cut, whole) = self.0.split_at(self.0.iter().rposition(|words| !words.whole).map_or(0, |last| last + 1));
        let end = Self(whole.to_vec(), None);
        if !whole.is_empty() && end.width() < most {
            return Self(cut.to_vec(), None).cut(most - end.width()).then(end);
        }
        // The end of a name says more than its middle: what it ends in is kept.
        let head = most.saturating_sub(1) / 2;
        let tail = most.saturating_sub(1) - head;
        let (mut at, mut marked) = (0, false);
        let mut words = Vec::new();
        for word in &self.0 {
            let mut text = String::new();
            // What is seen as one sign is kept or left out whole: a joined emoji is one.
            for letter in word.text.graphemes(true) {
                let columns = letter.width();
                if at + columns <= head || at >= wide - tail {
                    text.push_str(letter);
                } else if !marked {
                    // The mark is ink's, so it is words of its own among the writer's.
                    let before = std::mem::take(&mut text);
                    words.extend((!before.is_empty()).then(|| Words { text: before.into(), ..word.clone() }));
                    words.push(Words { text: "\u{2026}".into(), own: Some(Own::Cut), ..word.clone() });
                    marked = true;
                }
                at += columns;
            }
            words.extend((!text.is_empty()).then(|| Words { text: text.into(), ..word.clone() }));
        }
        Self(words, None)
    }
}
