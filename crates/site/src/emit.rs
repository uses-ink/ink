mod feed;
mod file;
mod flow;
mod page;
mod picture;
mod redirect;
mod robots;
mod sitemap;
mod speculation;
mod style;
mod words;
mod xml;

use look::Font;
use model::{Look, Route};
use strum::VariantArray;

pub use feed::Feed;
pub use file::Files;
pub use page::{Around, Body, Command, Contents, Home, Missing, Pages, Scope, Search, Tags};
pub use picture::Pictures;
pub use redirect::Redirects;
pub use robots::Robots;
pub use sitemap::Sitemap;
pub use speculation::Speculation;
pub use style::Styles;
pub(crate) use words::Words;

/// The emitters every site gets: its home page, pages, tags and the one for addresses that lead nowhere, styles and fonts,
/// feed, sitemap, robots, alias redirects, pictures, other files, speculation rules.
pub type Standard =
    (Home, Pages, Tags, Missing, Styles, Feed, Sitemap, Robots, Redirects, Pictures, Files, Speculation);

/// The addresses of ink's own files, which nothing else on a site may have, whether or not this site has
/// the file: a feed can come with the next post.
pub struct Reserved;

impl Reserved {
    /// The file by which whoever writes a site to a disk knows the folder as ink's.
    pub const MARK: &'static str = ".ink-site";

    /// Those a site has that a writer may link to; the feed only when it has one.
    pub fn linkable(feed: bool) -> impl Iterator<Item = Route> {
        [Route::home(), Sitemap::route(), Robots::route()].into_iter().chain(feed.then(Feed::place))
    }

    /// Every one of them.
    pub fn routes() -> impl Iterator<Item = Route> {
        let looks = Look::VARIANTS;
        let fonts = looks.iter().flat_map(|look| Font::of(*look)).map(Styles::font);
        [Route::home(), Missing::route(), Styles::structure(), Styles::user(), Styles::feed()]
            .into_iter()
            .chain([
                Feed::place(),
                Sitemap::route(),
                Robots::route(),
                Speculation::route(),
                Styles::license(),
                Route::file(Self::MARK),
            ])
            .chain(looks.iter().map(|look| Styles::look(*look)))
            .chain(fonts)
    }
}
