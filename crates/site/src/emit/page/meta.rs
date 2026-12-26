use look::structure;
use model::{Mail, Tag};
use unspliced::{Halt, Out, Renderable, html};

use super::micro;
use super::when::When;
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// A day as a machine and as a reader have it.
pub type Day = (String, String);

/// What stands under the title of a writing: its days and how long it is to read.
pub struct Meta<'a> {
    pub voice: Voice<'a>,
    pub words: &'static Words,
    pub date: Option<&'a Day>,
    pub updated: Option<&'a Day>,
    pub minutes: &'a str,
    pub draft: bool,
}

impl<'a> Renderable for Meta<'a> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { voice, words, date, updated, minutes, draft } = *self;
        let changed = |(iso, long): &'a Day| html! { (words.updated) " " (When::updated(iso, long.clone())) };
        html! {
            @if draft {
                p.structure::META { (voice.ink(words, html! { (words.draft) span.structure::LENGTH { " " (minutes) } })) }
            } @else if let Some((iso, long)) = date {
                p.structure::META { (voice.ink(words, html! {
                    (When::published(iso, long.clone())) span.structure::LENGTH { ", " (minutes) }
                    @if let Some(day) = updated { ", " (changed(day)) }
                })) }
            } @else if let Some(day) = updated {
                p.structure::META { (voice.ink(words, changed(day))) }
            }
        }
        .render_to(out)
    }
}

/// The tags of a writing, under its text.
pub struct Tagged<'a> {
    pub voice: Voice<'a>,
    pub words: &'static Words,
    pub tags: &'a [&'a Tag],
}

impl<'a> Renderable for Tagged<'a> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { voice, words, tags } = *self;
        let name = |tag: &'a Tag| voice.writer(&tag.name, None, tag.name.as_str());
        html! {
            @if !tags.is_empty() {
                p.structure::TAGS {
                    (voice.ink(words, words.tagged.trim_end())) " "
                    @for (n, tag) in tags.iter().enumerate() {
                        @if n > 0 { ", " }
                        @match tag.list.as_ref().and_then(|list| list.leaves.first()) {
                            Some(leaf) => { a.micro::CATEGORY href=(&leaf.route) { (name(tag)) } },
                            None => { span.micro::CATEGORY { (name(tag)) } },
                        }
                    }
                }
            }
        }
        .render_to(out)
    }
}

/// What leads a reader to write to the writer about what they read.
pub struct Reply<'a> {
    pub voice: Voice<'a>,
    pub words: &'static Words,
    pub to: Option<&'a Mail>,
    pub title: &'a str,
}

impl Renderable for Reply<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { voice, words, to, title } = *self;
        html! {
            @if let Some(href) = to.and_then(|mail| mail.reply(title)) {
                p.structure::REPLY { a href=(&href) { (voice.ink(words, words.reply)) } }
            }
        }
        .render_to(out)
    }
}
