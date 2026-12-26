use model::{Key, Media, Path, Place};
use site::Tree;

use super::{Folder, Program};
use crate::body::Mark;
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::said::Said;
use crate::stand::{Stand, letter};

#[derive(Debug)]
pub struct Astro;

impl Astro {
    /// The folders whose files are pages whatever they say: <https://docs.astro.build/en/basics/project-structure/>
    const WRITTEN: [&'static str; 2] = ["src/content", "src/pages"];

    /// The folders a file names as those of its collections: `glob({ base: "./src/blog" })`, by
    /// <https://docs.astro.build/en/guides/content-collections/#the-glob-loader>
    fn bases(text: &str) -> impl Iterator<Item = &str> {
        text.split("base:").skip(1).filter_map(|rest| {
            let rest = rest.trim_start();
            let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\'' | '`'))?;
            rest.get(1..)?.split(quote).next()
        })
    }
}

impl Program for Astro {
    /// <https://docs.astro.build/en/guides/configuring-astro/#supported-config-file-types>
    fn known(&self, folder: Folder<'_>) -> bool {
        folder.has("astro.config.")
    }

    fn read(&self, _: &mut Said, tree: &Tree) -> Config {
        let named = tree.iter().filter(|(path, _)| path.as_str().starts_with("src/content.config."));
        let mut roots: Vec<Root> = Vec::new();
        for text in named.filter_map(|(_, blob)| blob.text().ok()) {
            // An address has the name of the collection, which is that of its folder.
            let above = Self::bases(&text).filter_map(Root::new).filter_map(|root| match &root.place {
                Place::At(folder) => Some(Root { place: folder.parent().map_or(Place::Root, Place::At), ..root }),
                Place::Root => None,
            });
            roots.extend(above);
        }
        roots.extend(Self::WRITTEN.iter().chain(&["src"]).filter_map(|folder| Root::new(folder)));
        roots.extend(Root::new("public").map(Root::served));
        Config { roots, ..Config::default() }
    }

    fn coded(&self) -> bool {
        true
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        let (rest, root) = folder.config.below(path)?;
        let Some(front) = front else {
            // What is beside the pages may be a part of the program; pictures are for people wherever they are.
            let shown = path.extension().is_some_and(|extension| Media::picture(&extension).is_some());
            return (shown || root.served).then(|| Stand::at(rest));
        };
        let written = front.given || Self::WRITTEN.iter().any(|folder| path.below(folder).is_some());
        if written && !root.served { Some(Stand::page(&rest, Some(front))?.dated()) } else { None }
    }

    /// Those of the package it uses, `github-slugger`: a dash for each blank, and nothing for signs but `-` and `_`.
    fn spelled(&self, name: &str) -> String {
        let kept = name.chars().flat_map(char::to_lowercase).filter(|c| letter(*c) || matches!(c, ' ' | '-' | '_'));
        kept.map(|c| if c == ' ' { '-' } else { c }).collect()
    }

    /// Only the slug has a meaning of its own: <https://docs.astro.build/en/guides/content-collections/#defining-custom-ids>. The day
    /// is called so in <https://docs.astro.build/en/recipes/rss/>, and `category` by those who write with it.
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Date) => &["pubDate"],
            Field::Filed => &["category"],
            Field::Slug => &["slug"],
            _ => &[],
        }
    }

    fn marks(&self) -> &'static [Mark] {
        &[]
    }

    /// The package its manual has for them: <https://docs.astro.build/en/recipes/rss/>
    fn feeds(&self, text: &str) -> bool {
        text.contains("@astrojs/rss")
    }
}
