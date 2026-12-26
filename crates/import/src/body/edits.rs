use std::ops::Range;

/// Changes to a text, each of some of its bytes.
#[derive(Debug, Default)]
pub struct Edits(Vec<(Range<usize>, String)>);

impl Edits {
    /// Puts `text` in the place of those bytes.
    pub fn put(&mut self, at: Range<usize>, text: String) {
        self.0.push((at, text));
    }

    /// The text with all of them made; of two that touch the same bytes, the first.
    pub fn made(mut self, text: &str) -> String {
        self.0.sort_by_key(|(at, _)| (at.start, at.end));
        let (mut out, mut done) = (String::with_capacity(text.len()), 0);
        for (at, new) in &self.0 {
            let Some(before) = text.get(done..at.start) else { continue };
            out.push_str(before);
            out.push_str(new);
            done = at.end;
        }
        out.push_str(text.get(done..).unwrap_or_default());
        out
    }
}
