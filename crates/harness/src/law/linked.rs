use std::collections::BTreeSet;

use model::{Code, Fate, Media, Path, Site};

use super::{Breach, Law, View};

/// Every picture and file that was sent has its line; one that is served is shown or linked to by the site, or named by
/// `unlinked`, and one that has no address for want of that says so.
#[derive(Debug, Clone, Copy, Default)]
pub struct Linked;

impl Linked {
    /// What a picture for the dark stands in for, told from its name alone.
    fn light(path: &Path) -> Option<String> {
        let plain = path.stem().strip_suffix(".dark")?;
        let ending = path.name().strip_prefix(path.stem())?;
        let name = [plain, ending].concat();
        Some(path.parent().map_or(name.clone(), |folder| format!("{folder}/{name}")))
    }

    /// Whether `unlinked` names the file at `path`, or a folder it is in.
    fn named(path: &str, names: &[String]) -> bool {
        names.iter().any(|name| {
            let name = name.trim_matches('/');
            name.is_empty() || path.strip_prefix(name).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}

impl Law for Linked {
    const NAME: &'static str = "linked";

    fn breaches(&self, view: &View<'_>) -> Vec<Breach> {
        let Some(folder) = view.folder() else { return Vec::new() };
        let led: BTreeSet<String> = view.led();
        let shown =
            |path: &str| led.contains(path) || Site::ICONS.contains(&path) || Self::named(path, &folder.unlinked);
        let mut breaches = Vec::new();
        for path in &folder.sent {
            let Some(extension) = path.extension() else { continue };
            if path.is_private() || Media::picture(&extension).or_else(|| Media::file(&extension)).is_none() {
                continue;
            }
            let breach = |detail: &str| Breach::of::<Self>(path.as_str(), detail);
            let Some(file) = view.report.find(path.as_str()) else {
                breaches.push(breach("it was sent and the report has no line for it"));
                continue;
            };
            match &file.fate {
                Fate::Published(..)
                    if !shown(path.as_str()) && !Self::light(path).is_some_and(|light| shown(&light)) =>
                {
                    breaches.push(breach("it is served, and nothing shows or links to it"));
                }
                Fate::Unlinked
                    if !file
                        .diagnostics
                        .iter()
                        .any(|note| matches!(note.code(), Code::FileUnlinked | Code::FileGone)) =>
                {
                    breaches.push(breach("it has no address, and no note says why"));
                }
                _ => {}
            }
        }
        breaches
    }
}
