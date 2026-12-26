use look::{Font, Script};
use model::{Look, Media, Route, Site};
use site::Styles;
use unspliced::keyword::AriaCurrent;
use unspliced::{Id, Raw, Render, Url, html};

use crate::drawing::grain;
use crate::front::join::PLACE;
use crate::generated::{SCRIPT, drawing};
use crate::icon::Icon;
use crate::sheet::{Sheet, class};

/// Where the words of a page begin, for who jumps over its menu.
pub const MAIN: Id = Id::new("main");

/// Where what runs this server can be read and taken, which its licence promises to whoever uses it.
pub const SOURCE: &str = env!("CARGO_PKG_REPOSITORY");

/// What ink's own drawn pages share: the head, the name at the top, the script.
pub struct Shell<'a> {
    /// The site of ink.
    pub site: &'a Site,
    /// Where the page lives.
    pub route: &'a Route,
    /// What the window is called.
    pub title: &'a str,
    /// One sentence about it, over that of the site.
    pub description: Option<&'a str>,
    /// Whether it has text as a writer sends it, in need of the structure all sites share.
    pub prose: bool,
    /// The picture shown beside a link to it.
    pub card: Option<Route>,
    /// Whether it is served at any address that leads nowhere, and has none of its own.
    pub stray: bool,
    /// The sheets of what it shows in a frame, asked for before the frame does.
    pub framed: Vec<&'a Route>,
}

impl Shell<'_> {
    /// The script, by a name that says what it holds.
    pub fn script() -> Route {
        Route::stamped("page", model::Hash::of(SCRIPT.as_bytes()).stamp(), "js")
    }

    /// The sheet, the script and the icon of these pages.
    pub fn dress() -> [(Route, Media, Vec<u8>); 3] {
        let (sheet, icon) = (Sheet::text(), Icon::text());
        [
            (Icon::route(&icon), Media::Svg, icon.into_bytes()),
            (Sheet::route(&sheet), Media::Css, sheet.into_bytes()),
            (Self::script(), Media::Script, SCRIPT.into()),
        ]
    }

    /// What a link of the menu is to who reads the page at `here`: that page, or the one it stands under.
    fn current(to: &Route, here: &Route) -> Option<AriaCurrent> {
        if to == here {
            return Some(AriaCurrent::Page);
        }
        here.as_str().starts_with(to.as_str()).then_some(AriaCurrent::True)
    }

    /// What a page ends with.
    pub fn end() -> impl Render {
        html! {
            footer.class::END {
                p { "made with " (drawing::LOVE.shown(class::LOVE)) span.class::UNSEEN { "love" } }
                a href=(Url::new(SOURCE)) { "source" }
            }
        }
    }

    /// The whole document around `body`. Its links lead to ink's own address, for it may be shown at another.
    pub fn page(self, body: impl Render) -> String {
        let Self { site, route, title, description, prose, card, stray, framed } = self;
        let address = &site.settings.address;
        let (home, sheet, script) = (address.at(&Route::home()), Sheet::route(&Sheet::text()), Self::script());
        let icon = Icon::route(&Icon::text());
        let join = address.at(&Route::home()).part(PLACE.as_str());
        let canonical = address.at(route);
        let look = Styles::look(Look::Crayon);
        let body = body.html();
        let letters = Script::of(&body);
        let fonts: Vec<_> = Font::first(Look::Crayon, letters).map(Font::route).collect();
        let menu = site.home.menu.iter().map(|(title, to)| (title, address.at(to), Self::current(to, route)));
        let menu: Vec<_> = menu.collect();
        let description = description.or(site.settings.description.as_deref());
        let structure = prose.then(Styles::structure);
        let card = card.map(|card| address.at(&card));
        html! {
            doctype
            html lang="en" class=(letters.class()) {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    title { (title) }
                    @if let Some(description) = description {
                        meta name="description" content=(description);
                        meta property="og:description" content=(description);
                    }
                    meta property="og:title" content=(title);
                    meta property="og:type" content="website";
                    meta property="og:site_name" content="ink";
                    @if !stray { meta property="og:url" content=(canonical.as_str()); }
                    @if let Some(card) = &card {
                        meta property="og:image" content=(card.as_str());
                        meta name="twitter:card" content="summary_large_image";
                    }
                    @if !stray { link rel="canonical" href=(&canonical); }
                    link rel="icon" href=(&icon) type="image/svg+xml";
                    @for font in &fonts { link rel="preload" href=(font) as="font" type="font/woff2" crossorigin="anonymous"; }
                    @for sheet in &framed { link rel="preload" href=(*sheet) as="style"; }
                    @if let Some(structure) = &structure { link rel="stylesheet" href=(structure); }
                    link rel="stylesheet" href=(&look);
                    link rel="stylesheet" href=(&sheet);
                    script src=(&script) defer { }
                }
                body {
                    a.class::SKIP href=(Url::to(MAIN)) { "to the words" }
                    (grain())
                    header.class::TOP {
                        a.class::LOGO href=(&home) { (drawing::MARK.shown(class::MARK)) span { "ink" } }
                        nav.class::LINKS { @for (title, link, current) in &menu { a href=(link) aria-current=[*current] { (title.as_str()) } } a href=(&join) { "getting in" } }
                    }
                    (Raw::trusted(&body))
                }
            }
        }
        .html()
    }
}
