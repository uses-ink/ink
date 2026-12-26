use pulldown_cmark::HeadingLevel;

use super::edits::Edits;

/// The headings of a text, in the order they stand there.
#[derive(Debug, Default)]
pub struct Levels(Vec<(HeadingLevel, usize)>);

impl Levels {
    /// Adds the one that begins at this byte.
    pub fn add(&mut self, level: HeadingLevel, at: usize) {
        self.0.push((level, at));
    }

    /// Lifts them all by as much when the uppermost is below the second level, which is the first under a title: programs that
    /// print the title large leave it to the writer to begin smaller.
    pub fn lift(self, edits: &mut Edits) {
        let below = match self.0.split_first() {
            Some(((HeadingLevel::H1, _), below)) => below,
            _ => &self.0,
        };
        let top = below.iter().map(|(level, _)| *level as usize).min().unwrap_or_default();
        let more = top.saturating_sub(HeadingLevel::H2 as usize);
        // Only those written with `#` can be so deep that there is something to take.
        for (_, at) in below {
            edits.put(*at..at + more, String::new());
        }
    }
}
