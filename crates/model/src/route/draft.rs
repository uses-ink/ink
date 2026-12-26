//! The addresses that not everyone is told.

use super::{Place, Route};
use crate::Path;

impl Route {
    /// The page of a draft, named by the first 16 of these bytes: `/drafts/0f3a…/`.
    pub(crate) fn draft(name: &[u8; 32]) -> Self {
        let name = name.iter().take(16).fold(String::new(), |name, byte| name + &format!("{byte:02x}"));
        Self::new(Place::At(Path::made(format_args!("{}{name}", &Self::DRAFTS[1..]))), true)
    }

    /// Where a browser brings the key of a preview shared on a network, under a name no site can have.
    #[must_use]
    pub fn door(key: &str) -> Self {
        Self::new(Place::At(Path::made(format_args!(".ink/key/{key}"))), false)
    }

    /// The address of the file at `file` as this page of a draft holds it: `/drafts/0f3a…/pics/boat.jpg`.
    #[must_use]
    pub fn holding(&self, file: &Self) -> Self {
        let (Place::At(draft), Place::At(path)) = (&self.0.place, &file.0.place) else { return file.clone() };
        Self::new(Place::At(Path::made(format_args!("{draft}/{path}"))), file.0.page)
    }

    /// The route as a log may hold it: whoever reads one learns the address of no draft.
    #[must_use]
    pub fn logged(&self) -> &str {
        if self.0.text.starts_with(Self::DRAFTS) { Self::DRAFTS } else { &self.0.text }
    }
}
