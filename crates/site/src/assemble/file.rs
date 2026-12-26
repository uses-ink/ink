use model::{Fate, Holder, Kind, Media, Name, Path, Problem, Report, Route};

use super::found::{Credentials, Sent};
use super::outputs::Outputs;
use super::shown::{Homes, fate, held, several};
use crate::Class;

/// Gives each file that is sent on as it is its address in each of its homes, and leaves out those whose address
/// is held.
pub fn place(files: Vec<(Sent<'_>, Homes)>, outputs: &mut Outputs, report: &mut Report) -> Vec<model::File> {
    let mut placed = Vec::new();
    for (Sent { path, media, blob }, homes) in files {
        let public = Route::kept(path);
        let routes: Vec<Route> = homes.iter().map(|home| held(home.as_ref(), &public)).collect();
        match routes.iter().try_for_each(|route| outputs.take(route, media, Holder::File(path.clone()))) {
            Ok(()) => {
                let mut notes = std::str::from_utf8(&blob.bytes).map(Credentials::notes).unwrap_or_default();
                notes.extend(several(&homes));
                report.add(path, fate(Kind::File, &homes, &public), notes);
                placed.extend(homes.iter().zip(routes).map(|(home, route)| {
                    let (bytes, source) = (blob.bytes.clone(), path.clone());
                    model::File { route, media, bytes, source, shut: home.is_some() }
                }));
            }
            Err(refused) => {
                report.leave(path, refused.into(), Vec::new());
            }
        }
    }
    placed
}

/// Says of a text file no page links to what would make a page of it, where it was surely meant as one: its name is
/// a page's before the `.txt`, or there is no page at all.
pub fn stray(report: &mut Report) {
    let paged = report.files().iter().any(|file| file.fate.page());
    let unlinked = report.files().iter().filter(|file| file.fate == Fate::Unlinked);
    let meant = unlinked.filter_map(|file| match &file.name {
        Name::Path(path) => Some((path.clone(), page(path, paged)?)),
        Name::Other(_) => None,
    });
    for (path, page) in meant.collect::<Vec<_>>() {
        // Renamed to one that is there, it would take its place.
        let held = path.sibling(&page).is_some_and(|held| report.line(&held).is_some());
        if let Some(line) = report.line(&path).filter(|_| !held) {
            report.note(line, [Problem::FilePage(page).into()]);
        }
    }
}

/// The name that makes a page of a text file that was meant as one, on a site that has a page or not.
fn page(path: &Path, paged: bool) -> Option<String> {
    path.extension().filter(|end| Media::file(end) == Some(Media::Text))?;
    let stem = path.stem();
    let end = std::path::Path::new(stem).extension();
    let named = end.is_some_and(|end| Class::MARKDOWN.iter().any(|page| end.eq_ignore_ascii_case(page)));
    match (named, paged) {
        (true, _) => Some(stem.to_owned()),
        (false, false) => Some(format!("{stem}.md")),
        (false, true) => None,
    }
}
