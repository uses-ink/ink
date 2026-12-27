use model::{Key, Path, Route, Special};
use site::Tree;

use super::{Folder, Hiding, Program};
use crate::body::Turn;
use crate::config::{Config, Root};
use crate::field::Field;
use crate::front::Front;
use crate::said::Said;
use crate::stand::Stand;
use crate::table::Value;

#[derive(Debug)]
pub struct Markdown;

impl Program for Markdown {
    fn known(&self, folder: Folder<'_>) -> bool {
        let own = folder.tree.get(&Special::Settings.path()).is_some();
        !own && folder.tree.iter().any(|(path, _)| Stand::markdown(path))
    }

    /// Folders programs keep all of a site in: which one this does is said nowhere.
    fn read(&self, _: &mut Said, _: &Tree) -> Config {
        let written = ["src", "content", "source", "site"].into_iter().filter_map(Root::new);
        let served = ["public", "static"].into_iter().filter_map(Root::new).map(Root::served);
        Config { roots: written.chain(served).collect(), ..Config::default() }
    }

    fn stand(&self, path: &Path, front: Option<&Front>, folder: Folder<'_>) -> Option<Stand> {
        // A site may be in a folder of a repository, where `_posts` says what it is to the program and not that nobody may see it.
        let posts = |part: &str| if part == "_posts" { "posts".to_owned() } else { part.to_owned() };
        let path = &path.parts().map(posts).collect::<Vec<_>>().join("/").parse::<Path>().ok()?;
        let index = Special::of(path) == Some(Special::Readme);
        if path.is_private() && !index || path.parent().is_some_and(|folder| folder.is_private()) {
            return None;
        }
        let inside = folder.config.below(path).map(|(rest, _)| rest);
        // When there is such a folder, what stands beside it is about the program.
        let apart = |other: &Path| Stand::markdown(other) && folder.config.below(other).is_some();
        if front.is_some() && inside.is_none() && path.depth() == 0 && folder.tree.iter().any(|(other, _)| apart(other))
        {
            return None;
        }
        let to = inside.unwrap_or_else(|| path.clone());
        let home = Special::of(&to) == Some(Special::Readme);
        Some(match front {
            None => Stand::at(to),
            Some(_) if home => Stand::at(to).dated(),
            Some(_) => Stand::page(&to, front)?.dated(),
        })
    }

    /// Nothing says how it was made, but for a page that names its own.
    fn route(&self, _: &Stand, front: &Front, _: &Config) -> Option<Route> {
        front.own()
    }

    fn hides(&self) -> &'static [Hiding] {
        &[("permalink", Value::denies), ("render", Value::denies), ("expiryDate", Value::holds)]
    }

    /// What hides words wherever it stands is told of all the same: it may come from a program that reads it there.
    fn shows(&self, turn: &Turn) -> bool {
        matches!(turn, Turn::Leave)
    }

    /// It may be of any program, so what the others call things counts.
    fn names(&self, field: Field) -> &'static [&'static str] {
        match field {
            Field::Own(Key::Tags) => &["tag"],
            Field::Own(Key::Description) => &["summary", "excerpt"],
            Field::Own(Key::Contents) => &["toc"],
            Field::Filed => &["categories", "category"],
            Field::Slug => &["slug"],
            Field::Address => &["permalink", "url"],
            _ => &[],
        }
    }
}
