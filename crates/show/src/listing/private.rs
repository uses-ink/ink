//! A folder of pages that its name keeps off the site, told of when it comes.

use std::collections::{BTreeMap, BTreeSet};

use model::{Change, Every, Fate, Media, Name, Report, Visible};

use super::sum::Sum;

/// The most folders that are named; where there are more, one fewer is, and how many are left.
const NAMED: usize = 4;

/// What one folder at the top of those kept off holds.
struct Held<'a> {
    /// The pages that a new name for its folders would publish.
    pages: usize,
    /// Each folder on the way to one of them that the name of keeps off.
    folders: BTreeSet<&'a str>,
    /// Whether all of it came with this upload.
    came: bool,
}

/// What is said of such folders, once for all: how many pages, which folders, why, and how to publish them.
pub fn folders(report: &Report) -> Option<String> {
    let mut held: BTreeMap<&str, Held<'_>> = BTreeMap::new();
    for file in report.files() {
        let Name::Path(path) = &file.name else { continue };
        let (marked, own) = marked(path.as_str());
        let Some(&first) = marked.first() else { continue };
        let held = held.entry(first).or_insert_with(|| Held { pages: 0, folders: BTreeSet::new(), came: true });
        held.came &= file.change == Change::New;
        let page = path.extension().is_some_and(|end| Media::MARKDOWN.contains(&end.as_str()));
        // A file with the mark in its own name stays off whatever its folders are called.
        if page && !own && file.fate == Fate::Private {
            held.pages += 1;
            held.folders.extend(marked);
        }
    }
    let told = held.values().filter(|held| held.came && held.pages > 0);
    let pages: usize = told.clone().map(|held| held.pages).sum();
    let folders: Vec<String> = told.flat_map(|held| &held.folders).map(|folder| Visible::line(folder)).collect();
    (pages > 0).then(|| say(pages, folders))
}

fn say(pages: usize, mut folders: Vec<String>) -> String {
    let (are, them, theirs) = if pages == 1 { ("is", "it", "its") } else { ("are", "them", "their") };
    let count = Sum::many(pages, "page");
    if let [folder] = folders.as_slice() {
        return format!(
            "{folder} holds {count} and is not on your site, for the _ in its name.\nto publish {them}, give the \
             folder a name without it"
        );
    }
    if folders.len() > NAMED {
        let more = folders.len() - (NAMED - 1);
        folders.truncate(NAMED - 1);
        folders.push(format!("{more} more"));
    }
    let folders = Every(&folders);
    format!(
        "{count} {are} not on your site, for the _ in the names of {theirs} folders: {folders}.\nto publish {them}, \
         give each a name without it"
    )
}

/// The folders on the way to a file whose name keeps it off the site, each with its slash, and whether the name of the
/// file does too.
fn marked(path: &str) -> (Vec<&str>, bool) {
    let mut end = 0;
    let mut folders = Vec::new();
    let mut own = false;
    for part in path.split_inclusive('/') {
        end += part.len();
        match (part.starts_with('_'), part.ends_with('/')) {
            (true, true) => folders.extend(path.get(..end)),
            (true, false) => own = true,
            _ => {}
        }
    }
    (folders, own)
}
