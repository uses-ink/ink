use std::num::NonZeroUsize;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::civil::Date;
use model::{Artifacts, Emit, Failed, Media, Report, Route, Site};
use unspliced::Render as _;

use super::Styles;
use super::flow::Voice;
use super::page::{Body, Reply, Scope};
use super::words::Words;
use super::xml::{Quoted, Xml};

/// The Atom feed of the newest posts, newest first, with their full text.
#[derive(Debug, Clone, Copy)]
pub struct Feed {
    /// How many posts it has at most. Readers keep those they saw, and load the whole feed every time they look.
    pub newest: NonZeroUsize,
}

impl Default for Feed {
    fn default() -> Self {
        Self { newest: const { NonZeroUsize::new(30).unwrap() } }
    }
}

impl Feed {
    /// The namespace of what ink says to someone who opens a feed in a browser.
    const NOTES: &'static str = "https://uses.ink/ns/feed";

    /// How the name of a feed ends, by which servers tell its kind.
    const ENDS: [&'static str; 3] = ["xml", "atom", "rss"];

    /// Whether a feed may be at an address.
    #[must_use]
    pub fn fits(route: &Route) -> bool {
        route.output().extension().is_some_and(|end| Self::ENDS.contains(&end.as_str()))
    }

    /// Where a feed lives.
    #[must_use]
    pub fn place() -> Route {
        Route::file("feed.xml")
    }

    /// Where the feed lives, when the site has one.
    #[must_use]
    pub fn route(site: &Site) -> Option<Route> {
        site.feed.then(Self::place)
    }
}

impl Emit for Feed {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let Some(route) = Self::route(site) else { return Ok(()) };
        let settings = &site.settings;
        let mut posts = site.newest();
        posts.truncate(self.newest.get());
        // Writings have days and no hour: a day begins when it does where the site is.
        let stamp = |date: Date| settings.timezone.opening(date).unwrap_or_else(|| Timestamp::MAX.to_string());
        // The feed last changed when the latest of its posts did.
        let latest = posts.iter().map(|(date, post)| post.updated.map_or(*date, |day| day.max(*date))).max();
        let Some(updated) = latest.map(stamp) else { return Ok(()) };
        let home = settings.address.at(&Route::home());
        let me = settings.address.at(&route);
        // Ids are for good, so a domain that comes or goes does not make old posts new to a reader.
        let lasting = |route: &Route| settings.given.at(route);
        let author = settings.author.clone().unwrap_or_else(|| settings.title.clone());
        let mut xml = Xml::start(route)?;
        xml.style(Styles::feed().href(), "text/css")?;
        let words = Words::of(settings.lang.as_ref());
        let mut root = vec![("xmlns", "http://www.w3.org/2005/Atom"), ("xml:base", home.as_str())];
        root.extend(settings.lang.as_ref().map(|lang| ("xml:lang", lang.as_str())));
        xml.open("feed", &root, |xml| {
            // A feed reader passes over what is not Atom; a browser shows it.
            xml.open("ink-note", &[("xmlns", Self::NOTES)], |xml| xml.text("p", words.feed))?;
            xml.text("title", &settings.title)?;
            if let Some(description) = &settings.description {
                xml.text("subtitle", description)?;
            }
            xml.text("id", lasting(&Route::home()).as_str())?;
            xml.text("updated", &updated)?;
            xml.empty("link", &[("rel", "self"), ("href", me.as_str())])?;
            xml.empty("link", &[("rel", "alternate"), ("href", home.as_str())])?;
            xml.open("author", &[], |xml| xml.text("name", &author))?;
            for (date, post) in posts {
                let url = settings.address.at(&post.route);
                let changed = stamp(post.updated.unwrap_or(date));
                let stamp = stamp(date);
                let mut entry = vec![("xml:base", url.as_str())];
                let own = post.lang.as_ref().filter(|lang| Some(*lang) != settings.lang.as_ref());
                entry.extend(own.map(|lang| ("xml:lang", lang.as_str())));
                xml.open("entry", &entry, |xml| {
                    xml.text("title", &post.title)?;
                    xml.text("id", lasting(&post.route).as_str())?;
                    xml.empty("link", &[("rel", "alternate"), ("href", url.as_str())])?;
                    xml.text("published", &stamp)?;
                    xml.text("updated", &changed)?;
                    for tag in post.tags.iter().filter_map(|id| site.tags.get(id.0)) {
                        xml.empty("category", &[("term", &tag.name)])?;
                    }
                    if let Some(description) = &post.description {
                        xml.text("summary", description)?;
                    }
                    xml.open("content", &[("type", "html")], |xml| {
                        let body = Body::new(&post.doc, site, post.look, Scope::Main).speaking(post.lang.as_ref());
                        xml.quote(&body.quoted(&post.route))?;
                        let (words, voice) = (Words::of(post.lang.as_ref()), Voice::of(post.lang.as_ref()));
                        let reply = Reply { voice, words, to: settings.mail(), title: &post.title };
                        xml.quote(&Arc::<str>::from(Quoted::of(&reply.html())).into())
                    })
                })?;
            }
            Ok(())
        })?;
        let (route, bytes) = xml.finish();
        for old in &site.feeds {
            out.put(old.clone(), Media::Atom, bytes.clone())?;
        }
        out.put(route, Media::Atom, bytes)?;
        Ok(())
    }
}
