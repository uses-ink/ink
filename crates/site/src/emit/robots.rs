use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};

use super::Sitemap;

/// `robots.txt`: everything may be read, and here is the sitemap.
#[derive(Debug, Clone, Copy, Default)]
pub struct Robots;

impl Robots {
    /// Where it lives.
    #[must_use]
    pub fn route() -> Route {
        Route::file("robots.txt")
    }
}

impl Emit for Robots {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let sitemap = site.settings.address.at(&Sitemap::route());
        out.put(Self::route(), Media::Text, format!("User-agent: *\nAllow: /\n\nSitemap: {sitemap}\n").into_bytes())?;
        Ok(())
    }
}
