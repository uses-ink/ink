use std::collections::BTreeSet;
use std::ops::Range;

use model::{Media, Path, Place};
use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

use super::Body;
use super::edits::Edits;
use super::levels::Levels;
use super::lines::Lines;
use super::turn::Target;
use crate::index::Index;

/// A link or picture that is open.
struct Open<'a> {
    at: Range<usize>,
    kind: LinkType,
    place: CowStr<'a>,
    title: CowStr<'a>,
    picture: bool,
    /// The words between its brackets.
    words: Option<Range<usize>>,
}

/// The text with its links leading to where the files went, and where those went that lead to nothing and are words now.
pub fn turned(Body { program, path, text, broken, .. }: Body<'_>, index: &Index<'_>) -> (String, BTreeSet<String>) {
    let options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_MATH | program.options();
    let mut edits = Edits::default();
    let (mut open, mut loose): (Vec<Open<'_>>, _) = (Vec::new(), BTreeSet::new());
    let (mut lines, mut levels) = (Lines::default(), Levels::default());
    let mut events = Parser::new_ext(text, options).into_offset_iter().peekable();
    while let Some((event, at)) = events.next() {
        let end = broken.then(|| lines.end(text, (&event, &at), events.peek().map(|(next, _)| next))).flatten();
        if let Some(end) = end {
            edits.put(end, "\\".to_owned());
        }
        if let Some(Open { words, .. }) = open.last_mut().filter(|open| at != open.at) {
            let start = words.as_ref().map_or(at.start, |words| words.start.min(at.start));
            *words = Some(start..words.as_ref().map_or(at.end, |words| words.end.max(at.end)));
        }
        match event {
            Event::Start(Tag::Link { link_type: kind, dest_url: place, title, .. }) => {
                open.push(Open { at, kind, place, title, picture: false, words: None });
            }
            Event::Start(Tag::Image { link_type: kind, dest_url: place, title, .. }) => {
                open.push(Open { at, kind, place, title, picture: true, words: None });
            }
            Event::Start(Tag::Heading { level, id, classes, attrs }) => {
                levels.add(level, at.start);
                // `{#id}` after a heading is its name there, and ink names them by their words.
                let set = attrs.iter().any(|(_, value)| value.is_some());
                let named = id.is_some() || !classes.is_empty() || set;
                let heading = text.get(at.clone()).filter(|_| named).unwrap_or_default();
                if let (Some(from), Some(to)) = (heading.rfind('{'), heading.rfind('}')) {
                    let from = heading.get(..from).map_or(from, |words| words.trim_end().len());
                    edits.put(at.start + from..at.start + to + 1, String::new());
                }
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if let Some(link) = open.pop() {
                    loose.extend(link.turn(path, text, index, &mut edits));
                }
            }
            _ => {}
        }
    }
    levels.lift(&mut edits);
    (edits.made(text), loose)
}

impl Open<'_> {
    /// Makes it lead there; gives where it was to lead when it became words.
    fn turn(self, path: &Path, text: &str, index: &Index<'_>, edits: &mut Edits) -> Option<String> {
        let mark = if self.picture { "![" } else { "[" };
        match self.kind {
            LinkType::Autolink | LinkType::Email => {}
            LinkType::WikiLink { has_pothole } => {
                // In a table the bar before the words has a backslash, which is not a part of the name.
                let place = self.place.trim_end_matches('\\');
                let words = self.words.and_then(|words| text.get(words)).filter(|_| has_pothole);
                let words = match words {
                    // A number there is how wide the picture is.
                    Some(words) if !self.picture || !Self::size(words) => words,
                    _ => "",
                };
                let Some(to) = index.note(path, place) else {
                    // A picture that is not there is one still, so that a build tells of it.
                    if self.picture && Place::typed(place).is_ok_and(|to| Self::shows(&to)) {
                        edits.put(self.at, format!("![{words}]({})", Target { place, title: &self.title }));
                        return None;
                    }
                    edits.put(self.at, if words.is_empty() { place } else { words }.to_owned());
                    return Some(place.to_owned());
                };
                // Only a picture can be shown in a page; a note is a link away.
                let shown = self.picture && Place::typed(&to).is_ok_and(|to| Self::shows(&to));
                let mark = if shown { mark } else { "[" };
                let words = if words.is_empty() && !shown { place } else { words };
                edits.put(self.at, format!("{mark}{words}]({})", Target { place: &to, title: &self.title }));
            }
            _ => {
                let to = index.link(path, &self.place).filter(|to| **to != *self.place)?;
                // From the end of its words on, so that what is changed in them stays.
                let start = self.words.map_or(self.at.start + mark.len(), |words| words.end);
                edits.put(start..self.at.end, format!("]({})", Target { place: &to, title: &self.title }));
            }
        }
        None
    }

    /// Whether words are how large a picture is: `300`, or `300x200`.
    fn size(words: &str) -> bool {
        words.split('x').all(|side| !side.is_empty() && side.bytes().all(|digit| digit.is_ascii_digit()))
    }

    fn shows(to: &Place) -> bool {
        let Place::At(path) = to else { return false };
        path.extension().is_some_and(|extension| Media::picture(&extension).is_some())
    }
}
