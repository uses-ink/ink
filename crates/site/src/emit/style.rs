use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use look::{Font, Poster, Sheets};
use model::{Artifacts, Emit, Failed, Hash, Look, Media, Report, Route, Site};
use strum::VariantArray;

/// The structure sheet, the sheet of every look in use, their fonts with the licences of those, the writer's own CSS, and an icon when they
/// sent none.
#[derive(Debug, Clone, Copy, Default)]
pub struct Styles;

impl Styles {
    /// Where the structure sheet is served.
    #[must_use]
    pub fn structure() -> Route {
        static ROUTE: LazyLock<Route> = LazyLock::new(|| Styles::stamped("structure", Sheets::structure()));
        ROUTE.clone()
    }

    /// Where a look's sheet is served.
    #[must_use]
    pub fn look(look: Look) -> Route {
        static ROUTES: LazyLock<BTreeMap<Look, Route>> = LazyLock::new(|| {
            Look::VARIANTS.iter().map(|look| (*look, Styles::stamped(look.into(), Sheets::look(*look)))).collect()
        });
        ROUTES.get(&look).cloned().unwrap_or_else(|| Self::stamped(look.into(), Sheets::look(look)))
    }

    /// A sheet of ink's own is named by what it holds, so a browser never has to ask for it twice.
    fn stamped(name: &'static str, sheet: &str) -> Route {
        Route::stamped(name, Hash::of(sheet.as_bytes()).stamp(), "css")
    }

    /// Where the writer's CSS is served: always here, so a page read while the site is replaced finds it.
    #[must_use]
    pub fn user() -> Route {
        Route::file("style.css")
    }

    /// Where the sheet a browser shows the feed in is served.
    #[must_use]
    pub fn feed() -> Route {
        static ROUTE: LazyLock<Route> = LazyLock::new(|| Styles::stamped("feed", Sheets::feed()));
        ROUTE.clone()
    }

    /// Where a browser looks for an icon, whatever a page says: ink's stands there on a site whose writer sent none.
    #[must_use]
    pub fn icon() -> Route {
        Route::file("favicon.ico")
    }

    /// Where the licences of the fonts are, on every site that has one of them.
    #[must_use]
    pub fn license() -> Route {
        Route::file("ink/fonts.txt")
    }

    /// Where a font is served.
    #[must_use]
    pub fn font(font: &Font) -> Route {
        font.route()
    }
}

impl Emit for Styles {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let looks: BTreeSet<Look> = [site.settings.look, site.home.look]
            .into_iter()
            .chain(site.writings.iter().chain(&site.drafts).map(|w| w.look))
            .chain(site.sections.iter().map(|s| s.look))
            .collect();
        out.keep(Self::structure(), Media::Css, Sheets::structure().as_bytes())?;
        if site.feed {
            out.keep(Self::feed(), Media::Css, Sheets::feed().as_bytes())?;
        }
        // Their own file of that name goes before it.
        let icon = Self::icon();
        if site.icon().is_none() && site.files.iter().all(|file| file.route != icon) {
            out.put(icon, Media::Svg, Poster::of(site.settings.look).palette.icon().into_bytes())?;
        }
        if looks.iter().any(|look| !Font::of(*look).is_empty()) {
            out.put(Self::license(), Media::Text, Font::LICENSE.as_bytes())?;
        }
        for look in looks {
            out.keep(Self::look(look), Media::Css, Sheets::look(look).as_bytes())?;
            for font in Font::of(look) {
                out.keep(Self::font(font), Media::Woff2, font.bytes)?;
            }
        }
        if let Some(style) = &site.style {
            out.put(Self::user(), Media::Css, style.as_bytes())?;
        }
        Ok(())
    }
}
