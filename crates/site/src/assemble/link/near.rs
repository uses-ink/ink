use model::{Anchor, Guess, Href, Local, Media, Near, Path, Place, Problem};

use super::{Anchors, Links};

impl Links {
    /// Why a link leads nowhere: the file was sent and is not on the site, or was never sent.
    pub(super) fn missing(&self, from: &Path, to: &Local, written: String) -> Problem {
        let Some(Place::At(path)) = &to.place else {
            return Problem::LinkMissing(Guess { written, near: Near::default() });
        };
        if let Some(&off) = self.off.get(path) {
            return Problem::LinkSkipped { link: written, off };
        }
        let guess = Guess { written, near: self.file(from, path) };
        match path.extension().and_then(|end| Media::picture(&end)) {
            Some(_) => Problem::PictureMissing(guess),
            None => Problem::LinkMissing(guess),
        }
    }

    /// Whether another guess may be made.
    fn guess(&self) -> bool {
        let left = self.guesses.get();
        self.guesses.set(left.saturating_sub(1));
        left > 0
    }

    /// The link, as written in `from`, to the file or folder on the site `typed` was probably meant to be: one
    /// with nearly its name, or with a date the writer left out. One in the folder it names goes first.
    fn file(&self, from: &Path, typed: &Path) -> Near {
        if !self.guess() {
            return Near::default();
        }
        let folder = typed.parent();
        let names = self.routes.iter().filter_map(|(path, route)| {
            let address = route.name().and_then(|name| Near::far(typed.stem(), name));
            let far = Near::far(typed.name(), path.name()).into_iter().chain(address).min()?;
            let moved = usize::from(path.parent() != folder);
            Some((far + moved, Href::between(from, path).typed()))
        });
        Near::nearest(names)
    }

    /// The heading of a page `typed` was probably meant to be.
    pub(super) fn heading(&self, typed: &Anchor, page: &Anchors) -> Near {
        if !self.guess() {
            return Near::default();
        }
        let names = page.top.iter().chain(&*page.inside);
        Near::nearest(
            names.filter_map(|name| Some((Near::far(typed.as_str(), name.as_str())?, Href::here(name).to_string()))),
        )
    }
}
