use model::{Artifact, Media};

use super::{Breach, Law, View};

/// What is at an address of a draft is shut and nothing else is, and no file holds the address of a draft but its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shut;

impl Shut {
    /// Where every draft lives.
    const DRAFTS: &str = "/drafts/";
    /// How many letters name one.
    const KEY: usize = 32;

    /// The drafts a text names, by the name of each.
    fn named(text: &str) -> impl Iterator<Item = &str> {
        let after = text.split(Self::DRAFTS).skip(1);
        after.filter_map(|after| {
            let (name, rest) = after.split_at_checked(Self::KEY)?;
            let hex = |c: char| c.is_ascii_hexdigit();
            (name.chars().all(hex) && !rest.starts_with(hex)).then_some(name)
        })
    }

    fn text(artifact: &Artifact) -> bool {
        matches!(artifact.media, Media::Html | Media::Xml | Media::Atom | Media::Css | Media::Text | Media::Rules)
    }
}

impl Law for Shut {
    const NAME: &'static str = "shut";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let mut breaches = Vec::new();
        for (route, artifact) in view.artifacts.iter() {
            let breach = |detail: &str| Breach::of::<Self>(route.as_str(), detail);
            let own = Self::named(route.as_str()).next();
            if own.is_some() != artifact.shut {
                breaches.push(breach("only and all of what a draft has is shut"));
            }
            let text = Self::text(artifact).then(|| String::from_utf8_lossy(&artifact.bytes));
            if text.is_some_and(|text| Self::named(&text).any(|named| Some(named) != own)) {
                breaches.push(breach("it holds the address of a draft that is not its own"));
            }
        }
        breaches
    }
}
