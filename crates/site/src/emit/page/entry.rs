use look::structure;
use model::{Lang, Listed, Route};
use unspliced::{Halt, Out, Renderable, html};

use crate::emit::flow::Voice;

/// What is listed without a date: pages and sections, each with the sentence its writer said of it.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub title: &'a str,
    pub route: &'a Route,
    pub description: Option<&'a str>,
    pub lang: Option<&'a Lang>,
}

impl<'a> Entry<'a> {
    pub fn of(listed: &'a Listed) -> Self {
        Self {
            title: &listed.title,
            route: &listed.route,
            description: listed.description.as_deref(),
            lang: listed.lang.as_ref(),
        }
    }
}

/// Such a list, or nothing when it is empty.
/// The second is how what stands around the list reads.
pub struct Entries<'a>(pub Vec<Entry<'a>>, pub Voice<'a>);

impl Renderable for Entries<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let voice = self.1;
        html! {
            @if !self.0.is_empty() {
                ul.structure::ENTRIES role="list" {
                    @for Entry { title, route, description, lang } in self.0.iter().copied() {
                        li {
                            a href=(route) { (voice.writer(title, lang, title)) }
                            @if let Some(description) = description { p { (voice.writer(description, lang, description)) } }
                        }
                    }
                }
            }
        }
        .render_to(out)
    }
}
