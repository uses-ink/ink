use model::{Fate, Kind, Lang, Look, Path, Problem, Report};

use super::{Opening, Section, Sections};

impl Sections {
    /// Gives each section the settings and readme of its folder; of two for one section, the first folder's.
    pub(super) fn settle(&mut self, opening: Opening, report: &mut Report) {
        for (folder, (path, settings, mut notes)) in opening.settings {
            match self.at(&folder) {
                None => {
                    notes.push(Problem::SettingsUnused.into());
                    report.add(path, Fate::Used(Kind::Settings), notes);
                }
                Some(Err(problem)) => {
                    report.leave(path, problem, notes);
                }
                Some(Ok(Section { settings: Some((by, _)), .. })) => {
                    report.leave(path, Problem::FileTwice(by.clone()), notes);
                }
                Some(Ok(section)) => {
                    report.add(&path, Fate::Used(Kind::Settings), notes);
                    section.settings = Some((path, settings));
                }
            }
        }
        for (folder, readme) in opening.readmes {
            match self.at(&folder) {
                None => {}
                Some(Err(problem)) => readme.leave(problem, report),
                Some(Ok(Section { readme: Some(by), .. })) => {
                    readme.leave(Problem::FileTwice(by.path.clone()), report);
                }
                Some(Ok(section)) => section.readme = Some(readme.settle(Fate::Used(Kind::Section), report)),
            }
        }
    }

    /// Titles each section and gives it its look and language: `_ink.toml` first, then its readme, which takes no
    /// language.
    pub(super) fn name(&mut self) {
        let mut looks: Vec<Option<Look>> = Vec::new();
        let mut langs: Vec<Option<Lang>> = Vec::new();
        for section in &mut self.list {
            let settings = section.settings.as_ref().map(|(_, settings)| settings);
            let readme = section.readme.as_ref();
            let above = || section.parent.and_then(|id| looks.get(id.0).copied().flatten());
            section.look = settings.and_then(|s| s.look).or_else(|| readme.and_then(|r| r.look)).or_else(above);
            let above = || section.parent.and_then(|id| langs.get(id.0).cloned().flatten());
            section.lang = settings.and_then(|s| s.lang.clone()).or_else(above);
            let title = settings.and_then(|s| s.title.clone()).or_else(|| readme.and_then(|r| r.title.clone()));
            if let Some(title) = title {
                section.title = title;
            }
            looks.push(section.look);
            langs.push(section.lang.clone());
        }
    }

    /// The section of a folder, to fill, or why it has none; `None` for a folder with nothing to list.
    fn at(&mut self, folder: &Path) -> Option<Result<&mut Section, Problem>> {
        match self.folders.get(folder)? {
            Ok(id) => self.list.get_mut(id.0).map(Ok),
            Err(problem) => Some(Err(problem.clone())),
        }
    }
}
