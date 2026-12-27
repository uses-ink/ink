use model::{Anchor, Guess, Href, Local, Media, Near, Off, Path, Place, Problem, Route};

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
        let near = if Self::host(&written) {
            Near::nearest(std::iter::once((0, format!("https://{written}"))))
        } else {
            self.file(from, path)
        };
        let guess = Guess { written, near };
        match path.extension().and_then(|end| Media::picture(&end)) {
            Some(_) => Problem::PictureMissing(guess),
            None => Problem::LinkMissing(guess),
        }
    }

    /// Whether a link is that of another site without its start: `www.wren.test`, or `wren.test/gears`.
    fn host(written: &str) -> bool {
        let first = written.split_once('/').map_or(written, |(first, _)| first);
        // A folder may be called `v1.2`, and no host ends in digits.
        let ends = |last: &str| last.len() > 1 && last.chars().all(char::is_alphabetic);
        let dotted = first.split('.').count() > 1 && first.split('.').next_back().is_some_and(ends);
        first.starts_with("www.") || written.contains('/') && !first.contains(' ') && !first.starts_with('.') && dotted
    }

    /// Whether another guess may be made.
    pub(super) fn guess(&self) -> bool {
        let left = self.guesses.get();
        self.guesses.set(left.saturating_sub(1));
        left > 0
    }

    /// The link, as written in `from`, to the file or folder on the site `typed` was probably meant to be: one
    /// with nearly its name, or with a date the writer left out. One in the folder it names goes first; only a picture stands for
    /// one.
    fn file(&self, from: &Path, typed: &Path) -> Near {
        if !self.guess() {
            return Near::default();
        }
        let folder = typed.parent();
        // A slip in the link may be why nothing links to a file, so those without an address are guessed too.
        let unlinked = self.off.iter().filter(|(_, off)| **off == Off::Unlinked).map(|(path, _)| (path, None));
        let routed = self.routes.iter().map(|(path, route)| (path, Some(route)));
        // A picture is guessed among pictures.
        let picture = |path: &Path| path.extension().is_some_and(|end| Media::picture(&end).is_some());
        let like = routed.chain(unlinked).filter(|(path, _)| !picture(typed) || picture(path));
        let names = like.filter_map(|(path, route)| {
            let address = route.and_then(Route::name).and_then(|name| Near::far(typed.stem(), name));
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
