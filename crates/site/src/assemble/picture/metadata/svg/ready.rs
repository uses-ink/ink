use std::collections::BTreeSet;

use cssparser::{Delimiter, ParseError, Parser, Token};
use model::Reason;
use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::name::{Namespace, ResolveResult};
use quick_xml::{NsReader, Reader, Writer};

use super::Stain;

/// A drawing made ready for `svg-hush`: without what that would leave in, or cut out along with its surroundings.
pub struct Ready {
    /// It, to be cleaned.
    pub bytes: Vec<u8>,
    /// The elements it has, in the order they come in, but for those a reader never sees.
    pub names: Vec<String>,
    /// The first element that shows something from outside the drawing.
    pub outer: Option<String>,
}

impl Ready {
    /// Stands between two tags with nothing between them: `svg-hush` puts lines and spaces there, which a text shows.
    /// No text has it, for it is no character.
    const SEAM: char = '\u{fdd0}';

    const SVG: Namespace<'static> = Namespace("http://www.w3.org/2000/svg");

    /// What no reader sees, whether it is there or not.
    const UNSEEN: [&'static str; 2] = ["metadata", "script"];

    /// Reads a drawing as it was sent.
    pub fn of(sent: &[u8]) -> Result<Self, Stain> {
        let mut reader = NsReader::from_reader(sent);
        let mut writer = Writer::new(Vec::with_capacity(sent.len()));
        let mut ready = Self { bytes: Vec::new(), names: Vec::new(), outer: None };
        let (mut depth, mut seam, mut styled) = (0_usize, false, false);
        let mut held = Vec::new();
        loop {
            held.clear();
            let (space, event) =
                reader.read_resolved_event_into(&mut held).map_err(|error| Stain::Broken(Reason::of(error)))?;
            let drawn = space == ResolveResult::Bound(Self::SVG);
            let tag = matches!(event, Event::Start(_) | Event::Empty(_) | Event::End(_));
            if tag && seam && depth > 0 {
                writer.write_event(Event::Text(BytesText::from_escaped(Self::SEAM.to_string()))).map_err(Self::full)?;
            }
            let event = match event {
                Event::Eof => break,
                Event::Comment(_) | Event::PI(_) => continue,
                Event::Start(start) if Self::unseen(&start, drawn) => {
                    let end = start.into_owned();
                    reader.read_to_end_into(end.name(), &mut held).map_err(|error| Stain::Broken(Reason::of(error)))?;
                    continue;
                }
                Event::Empty(start) if Self::unseen(&start, drawn) => continue,
                Event::Start(start) => {
                    depth += 1;
                    styled = start.local_name().as_ref() == "style";
                    Event::Start(ready.element(&start))
                }
                Event::Empty(start) => Event::Empty(ready.element(&start)),
                Event::End(end) => {
                    depth = depth.saturating_sub(1);
                    styled = false;
                    Event::End(end)
                }
                Event::Text(text) if styled => Event::Text(BytesText::from_escaped(Self::sheet(&text))),
                Event::CData(text) if styled => {
                    let sheet = Self::sheet(&text);
                    Event::Text(BytesText::new(&sheet).into_owned())
                }
                other => other,
            };
            writer.write_event(event).map_err(Self::full)?;
            seam = tag;
        }
        ready.bytes = writer.into_inner();
        Ok(ready)
    }

    /// The first element the drawing shows no more, now that it is `clean`.
    pub fn lost(&self, clean: &[u8]) -> Option<String> {
        let mut reader = Reader::from_reader(clean);
        let (mut left, mut held) = (BTreeSet::new(), Vec::new());
        loop {
            held.clear();
            match reader.read_event_into(&mut held) {
                Ok(Event::Start(start) | Event::Empty(start)) => {
                    left.insert(start.local_name().as_ref().to_owned());
                }
                Ok(Event::Eof) | Err(_) => break,
                Ok(_) => {}
            }
        }
        self.names.iter().find(|name| !left.contains(*name)).or(self.outer.as_ref()).cloned()
    }

    /// Takes the seams out of what was cleaned.
    pub fn whole(clean: Vec<u8>) -> Result<Vec<u8>, Stain> {
        let clean = String::from_utf8(clean).map_err(|error| Stain::Broken(Reason::of(error)))?;
        Ok(clean.split(Self::SEAM).collect::<String>().into_bytes())
    }

    /// Whether an element is the note of an editor, or nothing that draws: `drawn` says that it is one of SVG, whatever
    /// stands before its name.
    fn unseen(start: &BytesStart<'_>, drawn: bool) -> bool {
        let name = start.name();
        (name.prefix().is_some() && !drawn) || Self::UNSEEN.contains(&name.local_name().as_ref())
    }

    /// An element less what an editor wrote on it, and less what leads out of the drawing: a page shows a drawing as
    /// a picture, in which a browser loads nothing more, and an address can tell the folder it was drawn in.
    fn element(&mut self, start: &BytesStart<'_>) -> BytesStart<'static> {
        let name = start.local_name().as_ref().to_owned();
        let mut kept = BytesStart::new(start.name().as_ref().to_owned());
        for held in start.attributes().with_checks(false).flatten() {
            let key = held.key.local_name();
            let own = held.key.as_ref().starts_with("data-");
            let inner = ["#", "data:"].iter().any(|start| held.value.trim_start().starts_with(start));
            let outer = key.as_ref() == "href" && !inner;
            if outer && name != "a" {
                self.outer.get_or_insert_with(|| name.clone());
            }
            if !own && !outer {
                kept.push_attribute(held);
            }
        }
        self.names.push(name);
        kept
    }

    /// A style sheet without its imports, which would load others.
    fn sheet(text: &str) -> String {
        let (mut parser, mut kept) = (Parser::new(text), String::with_capacity(text.len()));
        loop {
            let start = parser.position();
            let import = match parser.next_including_whitespace_and_comments() {
                Ok(Token::AtKeyword(name)) => name.eq_ignore_ascii_case("import"),
                Ok(_) => false,
                Err(_) => {
                    kept.push_str(parser.slice_from(start));
                    return kept;
                }
            };
            if import {
                let past = parser.parse_until_after(Delimiter::Semicolon, |rest| {
                    while rest.next().is_ok() {}
                    Ok::<_, ParseError<()>>(())
                });
                debug_assert!(past.is_ok(), "nothing in it fails");
            } else {
                kept.push_str(parser.slice_from(start));
            }
        }
    }

    fn full(error: impl std::fmt::Display) -> Stain {
        Stain::Broken(Reason::of(error))
    }
}
