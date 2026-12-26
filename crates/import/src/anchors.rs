use std::collections::BTreeMap;

use html5gum::{HtmlString, Token};
use model::Anchor;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use site::Markdown;

use crate::body::{said, tokens};

/// The places in a text that a link may name, each as the anchor its heading has on a page of ink's.
#[derive(Debug, Default)]
pub struct Anchors {
    /// Those of the headings, with the number to try next when one is wanted again.
    own: BTreeMap<Anchor, usize>,
    /// Names the writer gave a heading, or a place right above one.
    named: BTreeMap<Anchor, Anchor>,
    /// By their letters and digits alone, for programs differ in what they make of the rest; `None` for more than one.
    bare: BTreeMap<String, Option<Anchor>>,
    /// Names no heading came after yet.
    waiting: Vec<Anchor>,
    /// The words of the heading that is open.
    open: Option<String>,
}

impl Anchors {
    /// The places in a text.
    pub fn of(text: &str) -> Self {
        let mut anchors = Self::default();
        for event in Parser::new_ext(text, Markdown::options() | Options::ENABLE_HEADING_ATTRIBUTES) {
            match event {
                Event::Start(Tag::Heading { id, .. }) => {
                    anchors.waiting.extend(id.map(|id| Anchor::from_text(&id)));
                    anchors.open = Some(String::new());
                }
                Event::End(TagEnd::Heading(_)) => anchors.heading(),
                Event::Text(words) | Event::Code(words) => anchors.words(&words),
                Event::Html(html) | Event::InlineHtml(html) => {
                    for token in tokens(&html) {
                        anchors.tag(&token);
                    }
                }
                _ => {}
            }
        }
        anchors
    }

    fn tag(&mut self, token: &Token<usize>) {
        match token {
            Token::StartTag(tag) => {
                for said in ["id", "name"].iter().filter_map(|name| tag.attributes.get(name.as_bytes())) {
                    self.waiting.push(Anchor::from_text(&String::from_utf8_lossy(said)));
                }
                if Self::heads(&tag.name) {
                    self.open = Some(String::new());
                }
            }
            Token::EndTag(tag) if Self::heads(&tag.name) => self.heading(),
            token => {
                if let Some(words) = said(token) {
                    self.words(&words);
                }
            }
        }
    }

    /// Whether a tag of this name is a heading.
    fn heads(name: &HtmlString) -> bool {
        matches!(name.as_slice(), [b'h', b'1'..=b'6'])
    }

    fn words(&mut self, words: &str) {
        match &mut self.open {
            Some(open) => open.push_str(words),
            // What is named is these words, and they have no anchor.
            None if !words.trim().is_empty() => self.waiting.clear(),
            None => {}
        }
    }

    /// Closes a heading, which has the anchor ink gives it.
    fn heading(&mut self) {
        let Some(words) = self.open.take() else { return };
        let plain = Anchor::from_text(&words);
        let mut anchor = plain.clone();
        while self.own.contains_key(&anchor) {
            let next = self.own.entry(plain.clone()).or_insert(2);
            anchor = plain.numbered(*next);
            *next += 1;
        }
        self.own.insert(anchor.clone(), 2);
        for name in self.waiting.drain(..) {
            self.named.entry(name).or_insert_with(|| anchor.clone());
        }
        self.bare.entry(Self::bare(&anchor)).and_modify(|one| *one = None).or_insert(Some(anchor));
    }

    fn bare(anchor: &Anchor) -> String {
        anchor.as_str().chars().filter(|letter| letter.is_alphanumeric()).collect()
    }

    /// The anchor of what a link calls by this name; `None` when nothing is, or the name is that anchor.
    pub fn at(&self, name: &Anchor) -> Option<&Anchor> {
        self.named.get(name).filter(|anchor| *anchor != name).or_else(|| {
            let other = (!self.own.contains_key(name)).then(|| self.bare.get(&Self::bare(name)))?;
            other?.as_ref()
        })
    }
}
