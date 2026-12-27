//! The picture a text chose for links to it.

use model::{Either, Key, Media, Misfit, Path, Problem, Route};

use super::Links;
use crate::assemble::said::Chosen;
use crate::table::Typed;

impl Links {
    /// The route of the picture the front matter of `from` names.
    ///
    /// # Errors
    /// Why it names none that may be shown elsewhere.
    pub fn image(
        &self,
        from: &Path,
        Chosen { written: Typed { value: written, .. }, to }: &Chosen,
    ) -> Result<Route, Problem> {
        let misfit = || {
            let kinds = Media::PREVIEWS.map(Media::name);
            let wanted = format!("a {} of this folder, like pics/a.jpg", Either(&kinds));
            Problem::FrontValue(Misfit { key: Key::Image, text: written.clone(), wanted })
        };
        let Some(to) = to else { return Err(misfit()) };
        match self.find(from, to) {
            Some(route) if self.previews.contains(&route) => Ok(route),
            Some(_) => Err(misfit()),
            None if self.unlinked(to) => Err(misfit()),
            None => Err(self.missing(from, to, written.clone())),
        }
    }
}
