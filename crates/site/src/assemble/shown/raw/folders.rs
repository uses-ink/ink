//! Which folders a text may show with one line, all their pictures at once.

use std::collections::{BTreeMap, BTreeSet};

use model::Path;

use super::Raw;
use super::letters::Letters;

/// The folders of a site, by what they are called.
pub struct Folders<'a> {
    files: BTreeMap<Option<Path>, Vec<&'a Path>>,
    names: BTreeSet<String>,
    /// How many letters the longest of those names has.
    longest: usize,
}

/// What some texts may show.
#[derive(Default)]
pub struct Named {
    folders: BTreeSet<Option<Path>>,
    /// All that are called so, wherever they are.
    names: BTreeSet<String>,
    /// Nobody knows which.
    any: bool,
}

impl<'a> Folders<'a> {
    /// The marks before an address in markdown, HTML and YAML.
    const OPENS: [char; 7] = ['(', '<', '[', '"', '\'', '=', ':'];
    /// Those behind one.
    const ENDS: [char; 9] = [')', '>', ']', '|', '"', '\'', '#', '?', '<'];

    pub fn of(all: &[&'a Path]) -> Self {
        let mut files: BTreeMap<Option<Path>, Vec<&Path>> = BTreeMap::new();
        for path in all {
            files.entry(path.parent()).or_default().push(path);
        }
        let names: BTreeSet<String> = files.keys().flatten().map(|folder| Raw::fold(folder.name())).collect();
        let longest = names.iter().map(|name| name.chars().count()).max().unwrap_or_default();
        Self { files, names, longest }
    }

    /// What lies in these.
    pub fn files(&self, named: &Named) -> impl Iterator<Item = &'a Path> {
        let called = |folder: &Path| named.names.contains(&Raw::fold(folder.name()));
        let there = self.files.iter().filter(move |(folder, _)| {
            named.any || named.folders.contains(*folder) || folder.as_ref().is_some_and(called)
        });
        there.flat_map(|(_, files)| files.iter().copied())
    }

    /// Takes in those that the text at `path` may show.
    pub fn read(&self, path: &Path, letters: &Letters, named: &mut Named) {
        for form in &letters.forms {
            let form = Raw::fold(form);
            for (at, _) in form.match_indices('/') {
                let (before, after) = (form.get(..at).unwrap_or_default(), form.get(at + 1..).unwrap_or_default());
                if !after.starts_with(|next: char| !next.is_whitespace() && !Self::ENDS.contains(&next)) {
                    named.any |= !letters.sure;
                    self.ended(path, before, named);
                }
            }
        }
    }

    /// Takes in the folder that what is `before` a last `/` names, in the text at `path`.
    fn ended(&self, path: &Path, before: &str, named: &mut Named) {
        let opens = |text: &str| {
            text.is_empty() || text.ends_with(|last: char| last.is_whitespace() || Self::OPENS.contains(&last))
        };
        // A browser takes both for one.
        let slash = |letter: char| matches!(letter, '/' | '\\');
        let rest = before.trim_end_matches(|letter| letter == '.' || slash(letter));
        // `https:` before them makes it a whole address; `[a]:` does not.
        let scheme = |text: &str| {
            text.strip_suffix(':').is_some_and(|name| name.ends_with(|last: char| last.is_ascii_alphanumeric()))
        };
        // The site itself, whatever it is called: `//wren.uses.ink/`, with as many of them before it as one likes.
        let host = before.rfind(slash).and_then(|at| before.get(..=at)).is_some_and(|start| {
            let outside = start.trim_end_matches(slash);
            start.len() - outside.len() > 1 && opens(outside) && !scheme(outside)
        });
        if opens(rest) || host {
            let above = std::iter::successors(Some(path.parent()), |folder| Some(folder.as_ref()?.parent()));
            named.folders.extend(above);
        } else if rest.len() < before.len() {
            named.any = true;
        }
        for (at, _) in before.char_indices().rev().take(self.longest) {
            let (outside, name) = before.split_at(at);
            // `my-trip/` is not `trip/`, but nothing says where a name with spaces in it begins.
            let inside = outside.ends_with(|last: char| last.is_ascii_alphanumeric() || last == '-');
            if !inside && self.names.contains(name) && !named.names.contains(name) {
                named.names.insert(name.to_owned());
            }
        }
    }
}
