use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};

use super::xml::Xml;

/// The sitemap: home, every section, tag and writing, with dates where there are some.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sitemap;

impl Sitemap {
    /// Where the sitemap lives.
    #[must_use]
    pub fn route() -> Route {
        Route::file("sitemap.xml")
    }
}

impl Emit for Sitemap {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let address = &site.settings.address;
        let sections = site.sections.iter().map(|section| &section.writings);
        let lists =
            std::iter::once(&site.home.posts).chain(sections).chain(site.tags.iter().filter_map(|t| t.list.as_ref()));
        let mut entries: Vec<(Route, Option<String>)> =
            lists.flat_map(|list| &list.leaves).map(|leaf| (leaf.route.clone(), None)).collect();
        entries.extend(site.index.iter().map(|index| (index.clone(), None)));
        entries.extend(site.writings.iter().map(|w| (w.route.clone(), w.changed().map(|d| d.to_string()))));
        let mut xml = Xml::start(Self::route())?;
        xml.open("urlset", &[("xmlns", "http://www.sitemaps.org/schemas/sitemap/0.9")], |xml| {
            for (route, date) in &entries {
                xml.open("url", &[], |xml| {
                    xml.text("loc", address.at(route).as_str())?;
                    match date {
                        Some(date) => xml.text("lastmod", date),
                        None => Ok(()),
                    }
                })?;
            }
            Ok(())
        })?;
        let (route, bytes) = xml.finish();
        out.put(route, Media::Xml, bytes)?;
        Ok(())
    }
}
