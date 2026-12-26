use model::{Code, Diagnostic, Name, Report, Special};
use show::Screen;

use crate::Failure;
use crate::error::Error;
use crate::publish::Publish;

/// What the writer has to put right, as a page of the preview shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrong(String);

impl Wrong {
    /// Why nothing could be built.
    pub fn of(failure: &exn::Exn<Error>) -> Self {
        Self(Failure::of(failure).drawn(&Screen::plain()))
    }

    /// What a page would not show by itself: a writing left out for a mistake, whose page is gone, a setting that
    /// did nothing, and a picture or a link that leads nowhere.
    pub fn noted(report: &Report) -> Vec<Self> {
        let mut wrong = Vec::new();
        for file in report.files() {
            let name = file.name.as_str();
            if Publish::lost(&file.name, &file.fate) {
                let why = file.diagnostics.first();
                wrong.extend(why.map(|note| Self::said(&format!("{name} is not on your site"), note)));
                continue;
            }
            let settings = matches!(&file.name, Name::Path(path) if Special::of(path) == Some(Special::Settings));
            let shown =
                |note: &&Diagnostic| settings || matches!(note.code(), Code::PictureMissing | Code::LinkMissing);
            wrong.extend(file.diagnostics.iter().filter(shown).map(|note| Self::said(name, note)));
        }
        wrong
    }

    fn said(head: &str, note: &Diagnostic) -> Self {
        let line = note.line.map(|line| format!("line {line}: ")).unwrap_or_default();
        let detail = note.problem.detail().map(|detail| format!("\n{detail}")).unwrap_or_default();
        let help = note.code().help();
        Self(format!("{head}\n{line}{}{detail}\nhelp: {help}", note.problem))
    }

    /// Its words.
    pub fn text(&self) -> &str {
        &self.0
    }
}
