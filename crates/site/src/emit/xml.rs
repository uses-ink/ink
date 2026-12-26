use std::sync::Arc;

use exn::ResultExt;
use model::{Failed, Route};
use quick_xml::Writer;
use quick_xml::escape::escape;
use quick_xml::events::{BytesDecl, BytesText, Event};

/// An XML file being written, with the route it will live at so a failure can say which.
pub struct Xml {
    writer: Writer<Vec<u8>>,
    route: Route,
}

/// Text as an XML file has it, escaped.
pub struct Quoted(Arc<str>);

impl Quoted {
    /// This text, escaped.
    pub fn of(text: &str) -> String {
        escape(Xml::clean(text)).into_owned()
    }
}

impl From<Arc<str>> for Quoted {
    /// One that [`Quoted::of`] made.
    fn from(escaped: Arc<str>) -> Self {
        Self(escaped)
    }
}

impl Xml {
    /// Starts a file with its declaration.
    pub fn start(route: Route) -> exn::Result<Self, Failed> {
        let mut xml = Self { writer: Writer::new(Vec::new()), route };
        let decl = Event::Decl(BytesDecl::new("1.0", Some("utf-8"), None));
        xml.writer.write_event(decl).or_raise(|| xml.failed())?;
        Ok(xml)
    }

    /// The sheet a browser shows the file in.
    pub fn style(&mut self, href: &str, kind: &str) -> exn::Result<(), Failed> {
        let failed = self.failed();
        let mut words = quick_xml::events::BytesStart::new("xml-stylesheet");
        words.push_attribute(("href", href));
        words.push_attribute(("type", kind));
        let content = String::from(&*words);
        self.writer.write_event(Event::PI(quick_xml::events::BytesPI::new(content))).or_raise(|| failed)
    }

    /// An element holding text.
    pub fn text(&mut self, name: &str, text: &str) -> exn::Result<(), Failed> {
        let failed = self.failed();
        self.writer
            .create_element(name)
            .write_text_content(BytesText::new(&Self::clean(text)))
            .map(|_| ())
            .or_raise(|| failed)
    }

    /// An element with attributes and nothing inside.
    pub fn empty(&mut self, name: &str, attributes: &[(&str, &str)]) -> exn::Result<(), Failed> {
        let failed = self.failed();
        self.writer
            .create_element(name)
            .with_attributes(Self::cleaned(attributes))
            .write_empty()
            .map(|_| ())
            .or_raise(|| failed)
    }

    /// An element with attributes, holding whatever `inner` writes.
    pub fn open(
        &mut self,
        name: &str,
        attributes: &[(&str, &str)],
        inner: impl FnOnce(&mut Self) -> exn::Result<(), Failed>,
    ) -> exn::Result<(), Failed> {
        let failed = self.failed();
        let start = quick_xml::events::BytesStart::new(name).with_attributes(Self::cleaned(attributes));
        let end = start.to_end().into_owned();
        self.writer.write_event(Event::Start(start)).or_raise(|| failed.clone())?;
        inner(self)?;
        self.writer.write_event(Event::End(end)).or_raise(|| failed)
    }

    /// Text inside the open element.
    pub fn quote(&mut self, text: &Quoted) -> exn::Result<(), Failed> {
        let failed = self.failed();
        self.writer.write_event(Event::Text(BytesText::from_escaped(&*text.0))).or_raise(|| failed)
    }

    /// The finished file: its route and bytes.
    pub fn finish(self) -> (Route, Vec<u8>) {
        (self.route, self.writer.into_inner())
    }

    /// The text without the characters XML 1.0 forbids (most controls, and two that are no characters), so
    /// a stray one in a title never makes the whole feed unreadable.
    fn clean(text: &str) -> std::borrow::Cow<'_, str> {
        // The rule `Char` of XML 1.0; a surrogate, which it leaves out too, is no `char`.
        let allowed = |c: char| matches!(c, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..);
        if text.chars().all(allowed) {
            text.into()
        } else {
            text.chars().filter(|&c| allowed(c)).collect::<String>().into()
        }
    }

    fn cleaned<'a>(attributes: &[(&'a str, &'a str)]) -> impl Iterator<Item = (&'a str, std::borrow::Cow<'a, str>)> {
        attributes.iter().map(|(name, value)| (*name, Self::clean(value)))
    }

    fn failed(&self) -> Failed {
        Failed::Write { route: self.route.clone() }
    }
}
