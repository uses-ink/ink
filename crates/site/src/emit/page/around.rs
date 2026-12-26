use model::{Address, Lang, Look, Masthead, Route, Site};

/// What stands around every page of a site, by whoever draws one: a build, which has the whole [`Site`], or a server, which
/// has its [`Masthead`].
#[derive(Clone, Copy)]
pub struct Around<'a> {
    /// Where the site lives.
    pub address: &'a Address,
    /// Its name.
    pub title: &'a str,
    /// Its look.
    pub look: Look,
    /// The language most of it is in.
    pub lang: Option<&'a Lang>,
    /// The ink its pages say they are made with.
    pub credit: Option<&'a Address>,
    /// Whether it has a feed.
    pub feed: bool,
    /// The writer's own icon.
    pub icon: Option<&'a Route>,
    /// Pages and sections linked in the header, in order.
    pub menu: &'a [(String, Route)],
    /// The site, for all that only its own pages show. The writer's style and footer are of that: on a page that has what
    /// a reader typed they could tell another site of it.
    pub site: Option<&'a Site>,
}

impl<'a> From<&'a Site> for Around<'a> {
    fn from(site: &'a Site) -> Self {
        let settings = &site.settings;
        Self {
            address: &settings.address,
            title: &settings.title,
            look: settings.look,
            lang: settings.lang.as_ref(),
            credit: settings.credit.as_ref(),
            feed: site.feed,
            icon: site.icon().map(|icon| &icon.route),
            menu: &site.home.menu,
            site: Some(site),
        }
    }
}

impl<'a> From<&'a Masthead> for Around<'a> {
    fn from(masthead: &'a Masthead) -> Self {
        let Masthead { address, title, look, lang, credit, feed, icon, menu } = masthead;
        let (lang, credit, icon) = (lang.as_ref(), credit.as_ref(), icon.as_ref());
        Self { address, title, look: *look, lang, credit, feed: *feed, icon, menu, site: None }
    }
}

impl From<Around<'_>> for Masthead {
    fn from(around: Around<'_>) -> Self {
        let Around { address, title, look, lang, credit, feed, icon, menu, site: _ } = around;
        Self {
            address: address.clone(),
            title: title.to_owned(),
            look,
            lang: lang.cloned(),
            credit: credit.cloned(),
            feed,
            icon: icon.cloned(),
            menu: menu.to_vec(),
        }
    }
}
