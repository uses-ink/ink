use quick_xml::events::Event;

use super::Outcome;
use crate::law::Law;

impl<L: Law> Outcome<L> {
    /// The paths the sitemap lists, the site's address taken off, in order.
    ///
    /// # Panics
    /// When the site has no sitemap, it is not XML, or it lists an address of another site.
    #[must_use]
    #[track_caller]
    pub fn sitemap(&self) -> Vec<String> {
        let xml = String::from_utf8_lossy(&self.served("/sitemap.xml").bytes);
        let address = self.case.plan().address.trim_end_matches('/');
        let path = |loc: &str| {
            loc.strip_prefix(address)
                .unwrap_or_else(|| panic!("the sitemap lists {loc}, not under {address}"))
                .to_owned()
        };
        let mut reader = quick_xml::Reader::from_str(&xml);
        let (mut paths, mut open) = (Vec::new(), None::<String>);
        loop {
            match reader.read_event().unwrap_or_else(|e| panic!("the sitemap is not XML: {e}")) {
                Event::Start(tag) if tag.name().as_ref() == "loc" => open = Some(String::new()),
                Event::Text(text) => {
                    if let Some(loc) = open.as_mut() {
                        loc.push_str(&text.xml10_content());
                    }
                }
                Event::End(tag) if tag.name().as_ref() == "loc" => paths.extend(open.take().map(|loc| path(&loc))),
                Event::Eof => return paths,
                _ => {}
            }
        }
    }
}
