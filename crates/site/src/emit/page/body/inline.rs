use look::structure;
use model::{Called, Inline, Link, Mark};
use unspliced::{AsUrl, Halt, Out, Render, Renderable, html};

use super::Shown;
use super::math::Drawn;
use super::shot::Shot;
use crate::emit::page::id::Part;
use crate::emit::page::tag_of;

#[derive(Clone, Copy)]
pub struct Inlines<'a>(
    pub &'a [Inline<Link>],
    pub &'a Shown<'a>,
    /// Whether they stand in a link, which may not hold another.
    pub bool,
);

impl Renderable for Inlines<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        for inline in self.0 {
            self.inline(inline).render_to(out)?;
        }
        Ok(())
    }
}

impl<'a> Inlines<'a> {
    /// Whether the words of a link are where it leads.
    fn bare(target: &Link, text: &[Inline<Link>]) -> bool {
        let short = |address: &str| {
            let address = address.split_once("://").map_or(address, |(_, rest)| rest);
            address.strip_suffix('/').unwrap_or(address).to_owned()
        };
        matches!((target, text), (Link::Web(url), [Inline::Text(said)]) if short(url.as_str()) == short(said))
    }

    fn inline(self, inline: &'a Inline<Link>) -> impl Render + 'a {
        let (shown, linked) = (self.1, self.2);
        let inner = move |inlines: &'a [Inline<Link>]| Inlines(inlines, shown, linked);
        html! {
            @match inline {
                Inline::Text(text) => { (text) },
                Inline::Code(code) => { code { (code) } },
                Inline::Math(formula) => { (Drawn(formula, shown.words.formula)) },
                Inline::Marked(mark, v) => {
                    @match mark {
                        Mark::Emphasis => { em { (inner(v)) } },
                        Mark::Strong => { strong { (inner(v)) } },
                        Mark::Strike => { s { (inner(v)) } },
                        Mark::Superscript => { sup { (inner(v)) } },
                        Mark::Subscript => { sub { (inner(v)) } },
                    }
                },
                Inline::Link { target, title, name, text } => {
                    (Anchored { target, title: title.as_deref(), name: name.as_ref(), shown, bare: Self::bare(target, text), text: Inlines(text, shown, true) })
                },
                Inline::Picture { target, alt, title } => { (Shot { target, alt, title: title.as_deref(), shown, linked }) },
                Inline::Break => { br; },
                Inline::Note(cite) => {
                    sup id=(shown.scope.id(Part::Cite(*cite))) { a href=(shown.down(Part::Note(cite.number))) aria-label=[shown.noted(cite.number)] { (cite.number) } }
                },
            }
        }
    }
}

impl Shown<'_> {
    /// What the number of a footnote is called, which alone says nothing to who hears it. A voice that reads another
    /// language than ink's words are in gets the number.
    fn noted(&self, number: usize) -> Option<String> {
        self.voice.lang.is_none_or(|lang| self.words.speaks(lang)).then(|| (self.words.noted)(number))
    }
}

/// A link around what leads there.
#[derive(Clone, Copy)]
pub struct Anchored<'a, T> {
    pub target: &'a Link,
    pub title: Option<&'a str>,
    /// What it is called, when what it is around says nothing.
    pub name: Option<&'a Called>,
    pub shown: &'a Shown<'a>,
    /// Whether its words are where it leads.
    pub bare: bool,
    pub text: T,
}

impl<T: Renderable + Copy> Renderable for Anchored<'_, T> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        match self.target {
            Link::Route(route, anchor) => self.link(self.shown.leads(route, anchor.as_ref())).render_to(out),
            Link::Anchor(anchor) => self.link(self.shown.down(Part::Heading(anchor))).render_to(out),
            Link::Web(url) => self.link(self.shown.out(url)).render_to(out),
            Link::Gone => self.text.render_to(out),
        }
    }
}

impl<T: Renderable> Anchored<'_, T> {
    fn link<'s>(&'s self, href: impl AsUrl + 's) -> impl Render + 's {
        let Self { title, name, text, shown, bare, .. } = self;
        let lang = name.and_then(|name| name.lang.as_ref()).filter(|lang| Some(*lang) != shown.voice.lang);
        html! { a class=(bare.then_some(structure::BARE)) href=(&href) title=[*title] aria-label=[name.map(|name| name.text.as_str())] lang=[tag_of(lang)] { (text) } }
    }
}
