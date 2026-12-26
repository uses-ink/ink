use look::structure;
use model::{Artifacts, Emit, Failed, Media, Report, Route, Site, Writing};
use unspliced::html;

use super::frame::Frame;
use super::list::Posts;
use super::{Body, Scope, micro};
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// The page for addresses that lead nowhere.
#[derive(Debug, Clone, Copy, Default)]
pub struct Missing;

impl Missing {
    /// How many of the newest posts it shows, to whoever came for one.
    pub(super) const NEWEST: usize = 5;

    /// Where it lives.
    #[must_use]
    pub fn route() -> Route {
        Route::file("404.html")
    }
}

impl Emit for Missing {
    fn emit(&self, site: &Site, out: &mut Artifacts, _report: &mut Report) -> exn::Result<(), Failed> {
        let (home, missing) = (Route::home(), Self::route());
        let (lang, look) = (site.settings.lang.as_ref(), site.settings.look);
        let words = Words::of(lang);
        let lost = site.lost.as_ref();
        let theirs = lost.and_then(|lost| lost.title.as_deref());
        let title = theirs.unwrap_or(words.missing);
        let voice = Voice::of(lang);
        let front = &home;
        // Words of theirs that say nothing would leave no way home.
        let said = lost.filter(|lost| lost.intro.words() > 0 || !lost.intro.pictures().is_empty());
        let frame = Frame { title: Some(title), ..Frame::of(site, &missing) };
        let newest: Vec<&Writing> = site.newest().into_iter().take(Self::NEWEST).map(|(_, post)| post).collect();
        let main = html! {
            article {
                @match theirs {
                    Some(theirs) => { h1 dir=[voice.flow.turn([theirs])] { (theirs) } },
                    None => { h1 { (voice.ink(words, words.missing)) } },
                }
                @if let Some(lost) = said {
                    div.micro::CONTENT { (Body::new(&lost.intro, site, look, Scope::Main)) }
                } @else {
                    p { (voice.ink(words, html! { (words.no_page) " " a href=(&front) { (words.home) } })) }
                }
            }
            @if !newest.is_empty() {
                h2.structure::YEAR { (voice.ink(words, words.newest)) }
                (Posts { writings: &newest, look, lang })
            }
        };
        let html = frame.page(main);
        out.put(missing, Media::Html, html.into_bytes())
    }
}
