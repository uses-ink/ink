//! What stands under every page: the writer's own footer, then the ways to follow the site, then what made it.

use look::structure;
use model::{Look, Route, Site};
use unspliced::keyword::Dir;
use unspliced::{Halt, Out, Renderable, html};

use super::around::Around;
use super::body::Body;
use super::id::Scope;
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// The footer of a page, or nothing when there is nothing to put in it.
pub struct End<'a> {
    pub around: Around<'a>,
    pub look: Look,
    /// Where the feed is, when the site has one.
    pub feed: Option<&'a Route>,
    /// The voice and the words of the site's language, which what is the site's speaks in.
    pub here: Voice<'a>,
    pub words: &'static Words,
    /// Said on a page that is in another.
    pub lang: Option<unspliced::Lang<'a>>,
    pub turn: Option<Dir>,
}

impl Renderable for End<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { around, look, feed, here, words, lang, turn } = *self;
        let Around { site, credit, .. } = around;
        let footer = site.and_then(|site| Some((site, site.footer.as_ref()?)));
        // Before the first post there is nothing to mail. With the feed off, its writer mails by hand.
        let signup =
            site.and_then(|site| site.settings.newsletter.as_ref().filter(|_| site.feed || !site.settings.feed));
        let credit = credit.map(|ink| ink.at(&Route::home()));
        let search = site.is_some_and(Site::sought).then(Route::search);
        let ways = search.is_some() || signup.is_some() || feed.is_some() || credit.is_some();
        html! {
            @if footer.is_some() || ways {
                footer.structure::END lang=[lang.clone()] dir=[turn] {
                    @if let Some((site, footer)) = footer { div { (Body::new(footer, site, look, Scope::Footer)) } }
                    @if ways { p.structure::BELOW {
                        @if let Some(search) = &search { a href=(search) { (here.ink(words, words.search)) } " " }
                        @if let Some(signup) = signup { a href=(signup) { (here.ink(words, words.by_mail)) } " " }
                        @if let Some(feed) = feed { a href=(feed) { "rss" } }
                        @if let Some(credit) = &credit { " " a.structure::CREDIT href=(credit) { (here.ink(words, html! { (words.credit) strong { "ink" } })) } }
                    } }
                }
            }
        }
        .render_to(out)
    }
}
