use model::{Diagnostic, Fate, FileId, Holder, Kind, Media, Path, Problem, Report, Route};

use super::found::{Credentials, Sent};
use super::link::Links;
use super::outputs::Outputs;
use crate::Class;

/// A text file that was given its address: a page, to one who saved it as `.txt` by habit.
pub struct Plain {
    line: FileId,
    path: Path,
    route: Route,
}

/// Gives each file that is sent on as it is its address, and leaves out those whose address is held.
pub fn place(files: Vec<Sent<'_>>, outputs: &mut Outputs, report: &mut Report) -> (Vec<model::File>, Vec<Plain>) {
    let (mut placed, mut plain) = (Vec::new(), Vec::new());
    for Sent { path, media, blob } in files {
        let route = Route::kept(path);
        match outputs.take(&route, media, Holder::File(path.clone())) {
            Ok(()) => {
                let notes = std::str::from_utf8(&blob.bytes).map(Credentials::notes).unwrap_or_default();
                let line = report.add(path, Fate::Published(Kind::File, route.clone()), notes);
                if media == Media::Text {
                    plain.push(Plain { line, path: path.clone(), route: route.clone() });
                }
                placed.push(model::File { route, media, bytes: blob.bytes.clone(), source: path.clone() });
            }
            Err(refused) => {
                report.leave(path, refused.into(), Vec::new());
            }
        }
    }
    (placed, plain)
}

/// Says of a text file no link leads to what would make a page of it, where it was surely meant as one: its name is
/// a page's before the `.txt`, or there is no page at all.
pub fn stray(plain: Vec<Plain>, links: &Links, report: &mut Report) {
    let paged = report.files().iter().any(|file| file.fate.page());
    for Plain { line, path, .. } in plain.into_iter().filter(|file| !links.leads(&file.route)) {
        let stem = path.stem();
        let end = std::path::Path::new(stem).extension();
        let named = end.is_some_and(|end| Class::MARKDOWN.iter().any(|page| end.eq_ignore_ascii_case(page)));
        let page = match (named, paged) {
            (true, _) => stem.to_owned(),
            (false, false) => format!("{stem}.md"),
            (false, true) => continue,
        };
        // Renamed to one that is there, it would take its place.
        if path.sibling(&page).is_some_and(|held| report.line(&held).is_some()) {
            continue;
        }
        report.note(line, [Diagnostic::from(Problem::FilePage(page))]);
    }
}
