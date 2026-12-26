use std::ops::Range;

use model::Path;
use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag, TagEnd};

use super::edits::Edits;
use super::turn::Target;
use crate::engine::Engine;
use crate::index::Index;

/// Where a text is cut for whoever sees only its start.
const MORE: &str = "more";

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

/// The text with its links leading to where the files went.
pub fn turned(engine: Engine, path: &Path, text: &str, index: &Index<'_>) -> String {
    let mut options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES | Options::ENABLE_MATH;
    options.set(Options::ENABLE_WIKILINKS, engine == Engine::Obsidian);
    let mut edits = Edits::default();
    let mut open: Vec<Open<'_>> = Vec::new();
    for (event, at) in Parser::new_ext(text, options).into_offset_iter() {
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
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if let Some(link) = open.pop() {
                    link.turn(path, text, index, &mut edits);
                }
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                let html = html.trim_end();
                let said = html.strip_prefix("<!--").and_then(|html| html.strip_suffix("-->"));
                if said.is_some_and(|said| said.trim() == MORE) {
                    edits.put(at.start..at.start + html.len(), String::new());
                }
            }
            _ => {}
        }
    }
    edits.made(text)
}

impl Open<'_> {
    fn turn(self, path: &Path, text: &str, index: &Index<'_>, edits: &mut Edits) {
        let mark = if self.picture { "![" } else { "[" };
        match self.kind {
            LinkType::Autolink | LinkType::Email => {}
            LinkType::WikiLink { has_pothole } => {
                // In a table the bar before the words has a backslash, which is not a part of the name.
                let place = self.place.trim_end_matches('\\');
                let Some(to) = index.note(path, place) else { return };
                let words = self.words.and_then(|words| text.get(words)).filter(|_| has_pothole);
                let words = match words {
                    // A number there is how wide the picture is.
                    Some(words) if !self.picture || !Self::size(words) => words,
                    None if !self.picture => place,
                    _ => "",
                };
                // Only a picture can be shown in a page; a note is a link away.
                let shown = self.picture && to.trim_start_matches('/').parse::<Path>().is_ok_and(|to| Self::shows(&to));
                let mark = if shown { mark } else { "[" };
                let words = if words.is_empty() && !shown { place } else { words };
                edits.put(self.at, format!("{mark}{words}]({})", Target { place: &to, title: &self.title }));
            }
            _ => {
                let Some(to) = index.link(path, &self.place).filter(|to| **to != *self.place) else { return };
                // From the end of its words on, so that what is changed in them stays.
                let start = self.words.map_or(self.at.start + mark.len(), |words| words.end);
                edits.put(start..self.at.end, format!("]({})", Target { place: &to, title: &self.title }));
            }
        }
    }

    /// Whether words are how large a picture is: `300`, or `300x200`.
    fn size(words: &str) -> bool {
        words.split('x').all(|side| !side.is_empty() && side.bytes().all(|digit| digit.is_ascii_digit()))
    }

    fn shows(to: &Path) -> bool {
        to.extension().is_some_and(|extension| model::Media::picture(&extension).is_some())
    }
}
