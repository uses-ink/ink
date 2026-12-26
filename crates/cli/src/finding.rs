use std::fmt;

use camino::Utf8Path;
use model::{Diagnostic, Excerpt, Report, Visible};

use crate::Failure;

/// One thing to put right, said in a line as compilers say theirs, which editors and CI read: `path:line:column:
/// severity[code]: what`. The column counts bytes from one.
#[derive(Debug)]
pub struct Finding {
    file: String,
    at: Option<(usize, Option<usize>)>,
    severity: String,
    code: String,
    what: String,
}

impl Finding {
    /// Every note of a build of `folder`, a file after the other.
    pub fn of<'a>(folder: &'a Utf8Path, report: &'a Report) -> impl Iterator<Item = Self> + 'a {
        let files = report.files().iter();
        files.flat_map(move |file| {
            let name = Self::path(folder, file.name.as_str());
            file.diagnostics.iter().map(move |note| Self::note(name.clone(), note))
        })
    }

    /// What stopped a build of `folder`, when it is about a text in it.
    pub fn stopped(folder: &Utf8Path, failure: &Failure<'_>) -> Option<Self> {
        let Excerpt { origin, text, span, label } = failure.excerpt()?;
        let before = text.get(..span.start)?;
        let line = before.matches('\n').count() + 1;
        let column = span.start - before.rfind('\n').map_or(0, |end| end + 1) + 1;
        Some(Self {
            file: Self::path(folder, origin),
            at: Some((line, Some(column))),
            severity: "error".to_owned(),
            code: failure.code().to_owned(),
            what: format!("{}: {label}", failure.headline()),
        })
    }

    fn note(file: String, note: &Diagnostic) -> Self {
        let detail = note.problem.detail().map(|detail| format!("; {detail}")).unwrap_or_default();
        Self {
            file,
            at: note.line.map(|line| (line, note.columns.as_ref().map(|columns| columns.start + 1))),
            severity: note.code().severity().to_string(),
            code: note.code().to_string(),
            what: format!("{}{detail}", note.problem),
        }
    }

    /// The file as it is found from where `ink` was run, which is what opens it.
    fn path(folder: &Utf8Path, name: &str) -> String {
        if folder == "." { name.to_owned() } else { folder.join(name).into_string() }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", Visible::line(&self.file))?;
        if let Some((line, column)) = self.at {
            write!(f, "{line}:")?;
            if let Some(column) = column {
                write!(f, "{column}:")?;
            }
        }
        let what = self.what.split_whitespace().collect::<Vec<_>>().join(" ");
        write!(f, " {}[{}]: {}", self.severity, self.code, Visible::line(&what))
    }
}
