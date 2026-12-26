use unspliced::{Class, DateTime, Render, Renderable, html};

use super::micro;
use crate::emit::words::Words;

/// A date as a `<time>`: short in lists (`Dec 18`), in the words of the list.
pub struct When(pub Option<jiff::civil::Date>, pub &'static Words);

impl Renderable for When {
    fn render_to(&self, out: &mut unspliced::Out<'_>) -> Result<(), unspliced::Halt> {
        let Some(date) = self.0 else { return Ok(()) };
        let iso = date.to_string();
        let short = self.1.brief(date);
        Self::time(&iso, short, None).render_to(out)
    }
}

impl When {
    /// The whole day, in a list whose pages are of any year.
    pub fn full(date: Option<jiff::civil::Date>, words: &'static Words) -> impl Render {
        html! { @if let Some(date) = date { (Self::time(&date.to_string(), words.day(date), None)) } }
    }

    /// The day a page came out, on the page itself.
    pub fn published(iso: &str, text: String) -> impl Render + '_ {
        Self::time(iso, text, Some(micro::PUBLISHED))
    }

    /// The day it last changed.
    pub fn updated(iso: &str, text: String) -> impl Render + '_ {
        Self::time(iso, text, Some(micro::UPDATED))
    }

    /// A `<time>` with `text`, whose `datetime` is the ISO date (always a date unspliced accepts).
    fn time(iso: &str, text: String, class: Option<Class>) -> impl Render + '_ {
        html! {
            @match DateTime::checked(iso) {
                Ok(stamp) => { time class=(class) datetime=(stamp) { (text) } },
                Err(_) => { span { (text) } },
            }
        }
    }
}
