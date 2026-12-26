//! A document away from its page, as a feed has it: whoever reads it there knows nothing of the site, so every address
//! is whole.

use std::num::NonZeroU32;

use model::{Address, Anchor, Href, Route};
use unspliced::{AsUrl, Url, UrlBuf};

use super::Shown;
use crate::emit::page::id::{Id, Part};

/// Where a document that is read away was written, and how wide a picture may be there.
#[derive(Clone, Copy, Hash)]
pub struct Abroad<'a> {
    /// Where the site lives.
    pub address: &'a Address,
    /// The page the document is on.
    pub page: &'a Route,
    /// The most a picture is shown wide.
    pub narrowest: Option<NonZeroU32>,
}

impl Abroad<'_> {
    /// A size in pixels, no wider than a picture is shown away, and in proportion.
    pub fn fitted(&self, (width, height): (u32, u32)) -> (u32, u32) {
        let Some(most) = self.narrowest.map(NonZeroU32::get).filter(|most| *most < width) else {
            return (width, height);
        };
        let height = u64::from(height) * u64::from(most) / u64::from(width);
        (most, u32::try_from(height).unwrap_or(u32::MAX).max(1))
    }
}

/// A link, as short as it is on the page or whole where the page is not.
pub enum Way<T> {
    Near(T),
    Whole(model::Absolute),
}

impl<T: AsUrl> AsUrl for Way<T> {
    fn url(&self) -> Url<'_> {
        match self {
            Self::Near(near) => near.url(),
            Self::Whole(whole) => whole.url(),
        }
    }
}

impl<'a> Shown<'a> {
    /// The way to another site, which may be written without its scheme.
    pub fn out<'u>(&self, url: &'u UrlBuf) -> Way<&'u UrlBuf> {
        let whole = self.abroad.and_then(|abroad| abroad.address.whole(url.as_str()));
        whole.map_or(Way::Near(url), Way::Whole)
    }

    /// The way to a page or file of the site, and maybe a part of it.
    pub fn leads(&self, route: &'a Route, anchor: Option<&'a Anchor>) -> Way<Href> {
        let Some(abroad) = self.abroad else { return Way::Near(Href::to(route, anchor)) };
        let whole = abroad.address.at(route);
        Way::Whole(anchor.map(|anchor| whole.clone().part(&anchor.to_string())).unwrap_or(whole))
    }

    /// The way to a part of this document.
    pub fn down(&self, part: Part<'_>) -> Way<Id> {
        let id = self.scope.id(part);
        match self.abroad {
            None => Way::Near(id),
            Some(abroad) => Way::Whole(abroad.address.at(abroad.page).part(id.as_str())),
        }
    }
}
