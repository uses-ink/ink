//! A folder of pages that its name keeps off the site, told of when it comes.

use std::collections::BTreeMap;

use model::{Change, Fate, Media, Name, Report, Visible};

use super::sum::Sum;

/// What is said of such folders: which, how many pages, why, and how to publish them.
pub fn folders(report: &Report) -> Option<String> {
    // The pages of each, and whether all of it came with this upload.
    let mut folders: BTreeMap<&str, (usize, bool)> = BTreeMap::new();
    for file in report.files() {
        let Name::Path(path) = &file.name else { continue };
        let Some(folder) = outermost(path.as_str()) else { continue };
        let (pages, came) = folders.entry(folder).or_insert((0, true));
        let page = path.extension().is_some_and(|end| Media::MARKDOWN.contains(&end.as_str()));
        *pages += usize::from(page && file.fate == Fate::Private);
        *came &= file.change == Change::New;
    }
    let lines: Vec<String> = folders
        .into_iter()
        .filter(|(_, (pages, came))| *pages > 0 && *came)
        .map(|(folder, (pages, _))| {
            let (name, them) = (Visible::line(folder), if pages == 1 { "it" } else { "them" });
            let pages = Sum::many(pages, "page");
            format!(
                "{name} holds {pages} and is not on your site, for the _ in its name.\nto publish {them}, give the \
                 folder a name without it"
            )
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The first folder on the way to a file whose name keeps it off the site, with its slash.
fn outermost(path: &str) -> Option<&str> {
    let mut end = 0;
    path.split_inclusive('/').filter(|part| part.ends_with('/')).find_map(|part| {
        end += part.len();
        part.starts_with('_').then(|| path.get(..end)).flatten()
    })
}
