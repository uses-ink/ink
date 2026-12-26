mod results;

use look::structure;
use model::{Masthead, Route};
use unspliced::html;
use unspliced::keyword::{Enterkeyhint, Role};

use super::Missing;
use super::frame::Frame;
use crate::emit::flow::Voice;
use crate::emit::words::Words;
use crate::search::{Found, Hit, Library, Query, Step};
use results::Results;

/// The page a site is searched on. No build writes it: whoever serves the site draws it, once for each search.
pub struct Search<'a> {
    masthead: &'a Masthead,
}

/// What it says under its field.
enum Said<'a> {
    Nothing,
    Found(Found<'a>),
    None(Found<'a>, Vec<Hit<'a>>),
    Busy,
}

impl<'a> Search<'a> {
    /// That of a site.
    #[must_use]
    pub fn of(masthead: &'a Masthead) -> Self {
        Self { masthead }
    }

    /// The page with what `query` finds in `library` as long as there is `more` time.
    ///
    /// # Errors
    /// When the words of a page cannot be read.
    pub fn answer<L: Library<Key = Route>>(
        &self,
        query: &Query,
        library: &L,
        more: impl Fn(Step) -> bool,
    ) -> Result<String, L::Error> {
        if query.blank() {
            return Ok(self.blank(query));
        }
        let found = query.find(library, more)?;
        let said = if found.count == 0 {
            Said::None(found, Query::newest(library, Missing::NEWEST))
        } else {
            Said::Found(found)
        };
        Ok(self.draw(query, &said))
    }

    /// The page for who has typed nothing to look for yet.
    #[must_use]
    pub fn blank(&self, query: &Query) -> String {
        self.draw(query, &Said::Nothing)
    }

    /// The page for who cannot be answered now, with what they typed.
    #[must_use]
    pub fn busy(&self, query: &Query) -> String {
        self.draw(query, &Said::Busy)
    }

    fn draw(&self, query: &Query, said: &Said<'_>) -> String {
        let (route, lang) = (Route::search(), self.masthead.lang.as_ref());
        let (words, voice) = (Words::of(lang), Voice::of(lang));
        let (named, _) = voice.labelled(words);
        let field = html! {
            form.structure::SEARCH role=(Role::Search) action=(Route::search()) {
                input type="search" name=(Query::KEY) value=(query.typed()) maxlength=(Query::LETTERS) lang=[named.clone()] aria-label=(words.search) enterkeyhint=(Enterkeyhint::Search) autocomplete="off" autofocus=(query.blank());
                button { (voice.ink(words, words.search)) }
            }
        };
        let main = html! {
            article { h1 { (voice.ink(words, words.search)) } }
            (field)
            @match said {
                Said::Nothing => {},
                Said::Busy => { p { (voice.ink(words, words.busy)) } },
                Said::None(found, newest) => {
                    @if let Some(looked) = &Self::looked(words, found) { p { (voice.ink(words, looked)) } }
                    p { (voice.ink(words, (words.none)(query.typed()))) }
                    @if !newest.is_empty() {
                        h2.structure::YEAR { (voice.ink(words, words.newest)) }
                        (Results { all: newest, voice, words })
                    }
                },
                Said::Found(found) => {
                    @if let Some(looked) = &Self::looked(words, found) { p { (voice.ink(words, looked)) } }
                    p { (voice.ink(words, Self::counted(words, found))) }
                    (Results { all: &found.hits, voice, words })
                },
            }
        };
        Frame { title: Some(words.search), ..Frame::of(self.masthead, &route) }.page(main)
    }

    /// That not all pages were looked at, when it is so.
    fn looked(words: &Words, found: &Found<'_>) -> Option<String> {
        found.part.map(|(read, all)| (words.looked)(read, all))
    }

    fn counted(words: &Words, found: &Found<'_>) -> String {
        let (shown, all) = (found.hits.len(), found.count);
        let counted = if all > shown { (words.first)(shown, all) } else { (words.pages)(all) };
        if found.inside { format!("{} {counted}", words.inside) } else { counted }
    }
}
