use model::{Fate, Holder, Kind, Report, Route};

use super::found::{Credentials, Sent};
use super::outputs::Outputs;

/// Gives each file that is sent on as it is its address, and leaves out those whose address is held.
pub fn place(files: Vec<Sent<'_>>, outputs: &mut Outputs, report: &mut Report) -> Vec<model::File> {
    let mut placed = Vec::new();
    for Sent { path, media, blob } in files {
        let route = Route::kept(path);
        match outputs.take(&route, media, Holder::File(path.clone())) {
            Ok(()) => {
                let notes = std::str::from_utf8(&blob.bytes).map(Credentials::notes).unwrap_or_default();
                report.add(path, Fate::Published(Kind::File, route.clone()), notes);
                placed.push(model::File { route, media, bytes: blob.bytes.clone(), source: path.clone() });
            }
            Err(refused) => {
                report.leave(path, refused.into(), Vec::new());
            }
        }
    }
    placed
}
