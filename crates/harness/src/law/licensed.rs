use model::Media;
use site::Styles;

use super::{Breach, Law, View};

/// A site that holds a font of ink's holds what its makers ask to go with it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Licensed;

impl Law for Licensed {
    const NAME: &'static str = "licensed";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        if view.artifacts.get(&Styles::license()).is_some() {
            return Vec::new();
        }
        let fonts = view.artifacts.iter().filter(|(_, file)| file.media == Media::Woff2);
        let own = fonts.map(|(route, _)| route.href()).filter(|href| href.starts_with("/ink/"));
        own.map(|href| Breach::of::<Self>(href, format!("a font without {}", Styles::license()))).collect()
    }
}
