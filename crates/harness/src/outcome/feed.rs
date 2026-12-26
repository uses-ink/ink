use quick_xml::events::Event;

/// One item of a site's Atom feed, as a reader would see it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// Its title.
    pub title: String,
    /// Its id.
    pub id: String,
    /// The address it links to.
    pub link: String,
    /// When it was published, as written.
    pub published: String,
    /// Its summary, empty when it has none.
    pub summary: String,
    /// Its content, HTML as text.
    pub content: String,
}

impl Item {
    /// Every item of an Atom document, in order.
    ///
    /// # Panics
    /// When the document is not XML.
    #[must_use]
    pub fn all(xml: &str) -> Vec<Self> {
        let mut reader = quick_xml::Reader::from_str(xml);
        let (mut entries, mut path, mut current) = (Vec::new(), Vec::<String>::new(), None::<Self>);
        loop {
            match reader.read_event().unwrap_or_else(|e| panic!("the feed is not XML: {e}")) {
                Event::Start(tag) => {
                    let name = tag.name().as_ref().to_owned();
                    if name == "entry" {
                        current = Some(Self::default());
                    }
                    path.push(name);
                }
                Event::Empty(tag) if tag.name().as_ref() == "link" => {
                    let find = |name: &str| tag.attributes().flatten().find(|a| a.key.as_ref() == name);
                    let main = find("rel").is_none_or(|rel| rel.value.as_ref() == "alternate");
                    if let (Some(entry), Some(href), true) = (current.as_mut(), find("href"), main) {
                        entry.link = href.value.to_string();
                    }
                }
                Event::End(_) => {
                    if path.pop().as_deref() == Some("entry") {
                        entries.extend(current.take());
                    }
                }
                Event::Text(text) => Self::push(current.as_mut(), path.last(), &text.xml10_content()),
                Event::GeneralRef(entity) => {
                    let decoded = match entity.xml10_content().as_ref() {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        other => panic!("the feed uses an entity ink does not write: &{other};"),
                    };
                    Self::push(current.as_mut(), path.last(), decoded);
                }
                Event::CData(_) => panic!("ink writes no CDATA, and this reads none"),
                Event::Eof => return entries,
                _ => {}
            }
        }
    }

    fn push(entry: Option<&mut Self>, field: Option<&String>, text: &str) {
        let Some(entry) = entry else { return };
        let target = match field.map(String::as_str) {
            Some("title") => &mut entry.title,
            Some("id") => &mut entry.id,
            Some("published") => &mut entry.published,
            Some("summary") => &mut entry.summary,
            Some("content") => &mut entry.content,
            _ => return,
        };
        target.push_str(text);
    }
}
