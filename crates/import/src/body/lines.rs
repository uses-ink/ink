use std::ops::Range;

use pulldown_cmark::{Event, Tag, TagEnd};

/// Watches for lines that end in a paragraph, where some programs begin a new line and markdown does not.
#[derive(Debug, Default)]
pub struct Lines {
    /// Whether a heading is open, which is one line whatever it holds.
    headed: bool,
    /// Whether a picture came last, which has a line of its own.
    picture: bool,
}

impl Lines {
    /// What a line of a note in a quote begins with, which says its kind.
    const KIND: &'static str = "[!";

    /// What stands between the words of two lines, when this event is the end of one that should be kept.
    pub fn end(
        &mut self,
        text: &str,
        (event, at): (&Event<'_>, &Range<usize>),
        next: Option<&Event<'_>>,
    ) -> Option<Range<usize>> {
        let pictured = self.picture;
        self.picture =
            matches!(event, Event::End(TagEnd::Image)) || pictured && matches!(event, Event::End(TagEnd::Link));
        match event {
            Event::Start(Tag::Heading { .. }) => self.headed = true,
            Event::End(TagEnd::Heading(_)) => self.headed = false,
            Event::SoftBreak if !self.headed && !pictured && !matches!(next, Some(Event::Start(Tag::Image { .. }))) => {
                let before = text.get(..at.start)?.trim_end_matches([' ', '\t']);
                let line = before.lines().next_back().unwrap_or_default();
                let to = at.start + text.get(at.start..)?.find(['\r', '\n'])?;
                return (!line.trim_start_matches([' ', '>']).starts_with(Self::KIND)).then_some(before.len()..to);
            }
            _ => {}
        }
        None
    }
}
