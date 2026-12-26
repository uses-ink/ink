use url::Url;

use super::Local;
use crate::{Anchor, Path, Place, Route};

impl Local {
    pub(super) fn of(url: &Url, anchor: Option<Anchor>) -> Self {
        let decoded = Path::unescaped(url.path());
        let folder = url.path().ends_with('/');
        let place = decoded.and_then(|path| match path.trim_matches('/') {
            "" => Some(Place::Root),
            path => path.parse::<Path>().ok().map(Place::At),
        });
        let page = folder || matches!(&place, Some(Place::At(path)) if path.extension().is_none());
        Self { place, page, anchor }
    }

    /// The route with this address: a page needs no final `/`, so `/old` is `/old/`.
    #[must_use]
    pub fn route(&self) -> Option<Route> {
        Some(match self.place.as_ref()? {
            Place::Root => Route::home(),
            Place::At(path) if self.page => Route::under(path),
            Place::At(path) => Route::kept(path),
        })
    }
}
