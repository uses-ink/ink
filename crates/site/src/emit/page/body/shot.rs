use std::num::NonZeroU32;

use look::{structure, tints};
use model::{Absolute, Link, Mailed, Media, Picture, Site, Tint, Variant};
use unspliced::image::{Sizes, Wide};
use unspliced::{AsUrl, Class, Halt, Out, Renderable, Valid, html, value};

use super::abroad::Way;
use super::{Scope, Shown};
use crate::emit::flow::Voice;
use crate::emit::words::Words;

/// A picture in the text: smaller AVIF copies offered first when ink made them, its size always when known.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// Where it points.
    pub target: &'a Link,
    /// What it shows, in words.
    pub alt: &'a str,
    /// Its title.
    pub title: Option<&'a str>,
    /// The page it is drawn on.
    pub shown: &'a Shown<'a>,
    /// Whether it stands in a link.
    pub linked: bool,
}

impl Renderable for Shot<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let (alt, title) = (self.alt, self.title);
        let route = match self.target {
            Link::Route(route, _) => route,
            Link::Web(url) if self.shown.abroad.is_some() => {
                return Sent { src: &self.shown.out(url), alt, title, size: None }.render_to(out);
            }
            Link::Web(url) => return Img { src: url, alt, title, size: None, tint: None, paper: false }.render_to(out),
            Link::Anchor(_) | Link::Gone => return alt.render_to(out),
        };
        let picture = self.shown.pictures.get(route);
        let (size, tint) = (picture.and_then(|p| p.size), picture.and_then(|p| p.tint));
        // Where the page's sheet does not reach, a picture is one plain `img`: a mail program knows no other.
        if let Some(abroad) = self.shown.abroad {
            // Too wide to be shown in a mail, and no copy to show in its place: its words, leading to where it is.
            if picture.is_some_and(|p| matches!(p.mailed, Mailed::Words)) {
                let words = [Some(alt), title].into_iter().flatten().find(|words| !words.is_empty());
                let words = words.or_else(|| route.name()).unwrap_or_default();
                if self.linked {
                    return words.render_to(out);
                }
                let page = abroad.address.at(abroad.page);
                return html! { a href=(&page) { (words) } }.render_to(out);
            }
            let size = size.map(|size| abroad.fitted(size));
            let shown = picture.and_then(|p| p.mailed.copy()).map_or(route, |copy| &copy.route);
            return Sent { src: &Way::<Absolute>::Whole(abroad.address.at(shown)), alt, title, size }.render_to(out);
        }
        let dark = picture.and_then(|p| p.dark.as_ref()).and_then(|route| self.shown.pictures.get(route));
        // A drawing with one of its own for the dark needs no paper there.
        let paper = picture.is_some_and(|p| p.media == Media::Svg) && dark.is_none();
        let img = Img { src: route, alt, title, size, tint, paper };
        let copies = picture.map(|picture| Self::copies(&picture.variants)).filter(|copies| !copies.is_empty());
        if copies.is_none() && dark.is_none() {
            return img.render_to(out);
        }
        html! {
            picture {
                @if let Some(dark) = dark { (Night { picture: dark, sizes: self.shown.sizes }) }
                @if let Some(copies) = &copies { source type="image/avif" srcset=(copies) sizes=(self.shown.sizes); }
                (img)
            }
        }
        .render_to(out)
    }
}

/// A picture as it is sent away: what it shows and how large, and no more.
struct Sent<'a, U> {
    src: &'a U,
    alt: &'a str,
    title: Option<&'a str>,
    size: Option<(u32, u32)>,
}

impl<U: AsUrl> Renderable for Sent<'_, U> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { src, alt, title, size } = *self;
        let (width, height) = size.unzip();
        html! { img src=(src) alt=(alt) title=[title] width=[width] height=[height]; }.render_to(out)
    }
}

/// A picture drawn for a dark page, offered to readers who prefer one, but never to paper.
struct Night<'a> {
    picture: &'a Picture,
    sizes: Sizes<2>,
}

impl Night<'_> {
    const WHEN: &'static str = "screen and (prefers-color-scheme: dark)";
}

impl Renderable for Night<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { picture, sizes } = *self;
        let Ok(when) = Valid::<value::Media>::checked(Self::WHEN) else { return Ok(()) };
        let copies = Some(Shot::copies(&picture.variants)).filter(|copies| !copies.is_empty());
        // Its address holds no space: it is encoded.
        let Ok(whole) = Valid::<value::Srcset>::checked(picture.route.href()) else { return Ok(()) };
        let (width, height) = picture.size.unzip();
        html! {
            @if let Some(copies) = &copies { source media=(when) type="image/avif" srcset=(copies) sizes=(sizes); }
            source media=(when) srcset=(whole) width=[width] height=[height];
        }
        .render_to(out)
    }
}

/// The picture of a page in a list, of which the title beside it says all.
pub struct Tile<'a> {
    pub site: &'a Site,
    pub picture: &'a Picture,
    /// How wide it is shown.
    pub sizes: Sizes<2>,
}

impl Renderable for Tile<'_> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let lang = self.site.settings.lang.as_ref();
        let (words, voice) = (Words::of(lang), Voice::of(lang));
        let pictures = &self.site.pictures;
        let shown =
            Shown { pictures, sizes: self.sizes, scope: Scope::Main, abroad: None, words, voice, opening: None };
        let target = Link::Route(self.picture.route.clone(), None);
        Shot { target: &target, alt: "", title: None, shown: &shown, linked: false }.render_to(out)
    }
}

impl Shot<'_> {
    /// The smaller copies of a picture, for the browser to pick from.
    fn copies(variants: &[Variant]) -> Vec<Wide<'_>> {
        variants.iter().filter_map(|copy| Some(Wide::new(copy.route.url(), NonZeroU32::new(copy.width)?))).collect()
    }
}

/// An `<img>`, lazy, with its size when known so the page does not jump as it loads.
struct Img<'a, U> {
    src: &'a U,
    alt: &'a str,
    title: Option<&'a str>,
    size: Option<(u32, u32)>,
    tint: Option<Tint>,
    /// Whether it is a drawing, whose lines may stand on nothing.
    paper: bool,
}

impl<U: AsUrl> Renderable for Img<'_, U> {
    fn render_to(&self, out: &mut Out<'_>) -> Result<(), Halt> {
        let Self { src, alt, title, size, tint, paper } = *self;
        let (width, height) = size.unzip();
        html! {
            img src=(src) alt=(alt) title=[title] class=((tint.map(Self::class), paper.then_some(structure::PAPER))) width=[width] height=[height] loading="lazy" decoding="async";
        }
        .render_to(out)
    }
}

impl<U> Img<'_, U> {
    fn class(tint: Tint) -> Class {
        match tint {
            Tint::Black => tints::TINT_BLACK,
            Tint::Grey => tints::TINT_GREY,
            Tint::White => tints::TINT_WHITE,
            Tint::Red => tints::TINT_RED,
            Tint::Orange => tints::TINT_ORANGE,
            Tint::Yellow => tints::TINT_YELLOW,
            Tint::Green => tints::TINT_GREEN,
            Tint::Teal => tints::TINT_TEAL,
            Tint::Blue => tints::TINT_BLUE,
            Tint::Purple => tints::TINT_PURPLE,
            Tint::Pink => tints::TINT_PINK,
        }
    }
}
